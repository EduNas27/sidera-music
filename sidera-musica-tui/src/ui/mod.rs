// Desenho das telas.
mod eq;
mod gate;
mod keyboard;
mod library;
mod lists;
mod lyrics;
mod mini;
mod modal;
mod now;
mod player;
mod settings;
mod stats;
pub mod widgets;

use crate::app::{App, Hit, SCREENS, Screen};
use crate::config::Layout;
use crate::keys::Action;
use crate::theme::{self, Rgb};
use crate::util;
use image::DynamicImage;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};
use ratatui::style::{Modifier, Style};
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::protocol::Protocol;
use ratatui_image::{FilterType, Image, Resize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use widgets::*;

/// Capas: imagem de verdade (Kitty/Sixel/iTerm2) ou meio-blocos; miniaturas sempre em meio-blocos.
pub struct Covers {
    pub picker: Option<Picker>,
    images: HashMap<PathBuf, Option<DynamicImage>>,
    protos: HashMap<(PathBuf, u16, u16), Protocol>,
    thumbs: HashMap<(PathBuf, u16, u16), Option<(Vec<Rgb>, usize, usize)>>,
    /// escolha em F9 › Visualizador e capa
    pub mode: crate::config::Capa,
}

impl Covers {
    pub fn new(picker: Option<Picker>) -> Covers {
        Covers { picker, images: HashMap::new(), protos: HashMap::new(), thumbs: HashMap::new(), mode: crate::config::Capa::Automatica }
    }
    pub fn font_ratio(&self) -> f32 {
        self.picker.as_ref().map(|p| {
            let f = p.font_size();
            f.height as f32 / f.width.max(1) as f32
        }).filter(|r| *r > 1.0 && *r < 4.0).unwrap_or(2.0)
    }
    fn image(&mut self, p: &Path) -> Option<&DynamicImage> {
        if !self.images.contains_key(p) {
            if self.images.len() > 24 {
                self.images.clear();
                self.protos.clear();
            }
            let img = image::open(p).ok().map(|i| if i.width() > 900 { i.thumbnail(900, 900) } else { i });
            self.images.insert(p.to_path_buf(), img);
        }
        self.images.get(p).and_then(|x| x.as_ref())
    }
    /// Desenha a capa em `r` (que já tem a proporção certa).
    pub fn draw(&mut self, f: &mut Frame, r: Rect, p: Option<&Path>, pal: &theme::Palette) {
        let Some(p) = p.filter(|_| self.mode != crate::config::Capa::Desligada) else {
            cover_placeholder(f.buffer_mut(), r, pal);
            return;
        };
        if self.picker.is_none() {
            // console sem interface: sem capa (meio-blocos em 16 cores e ASCII só viram ruído)
            cover_placeholder(f.buffer_mut(), r, pal);
            return;
        }
        if self.mode == crate::config::Capa::MeioBlocos {
            if !self.thumb(f.buffer_mut(), r, p) {
                cover_placeholder(f.buffer_mut(), r, pal);
            }
            return;
        }
        let key = (p.to_path_buf(), r.width, r.height);
        if !self.protos.contains_key(&key) {
            let Some(img) = self.image(p).cloned() else {
                cover_placeholder(f.buffer_mut(), r, pal);
                return;
            };
            let picker = self.picker.as_ref().unwrap();
            // Scale: capas pequenas também crescem até o tamanho pedido
            match picker.new_protocol(img, Size::new(r.width, r.height), Resize::Scale(Some(FilterType::Triangle))) {
                Ok(pr) => {
                    if self.protos.len() > 64 {
                        self.protos.clear();
                    }
                    self.protos.insert(key.clone(), pr);
                }
                Err(_) => {
                    cover_placeholder(f.buffer_mut(), r, pal);
                    return;
                }
            }
        }
        if let Some(pr) = self.protos.get(&key) {
            fill(f.buffer_mut(), r, theme::PANEL);
            // capa que não é quadrada: fica no meio
            let s = pr.size();
            let (w, h) = (s.width.min(r.width), s.height.min(r.height));
            f.render_widget(Image::new(pr), Rect { x: r.x + (r.width - w) / 2, y: r.y + (r.height - h) / 2, width: w, height: h });
        }
    }
    /// Miniatura: imagem de verdade (Kitty/Sixel/iTerm2) ou meio-blocos.
    pub fn mini(&mut self, f: &mut Frame, r: Rect, p: Option<&Path>, pal: &theme::Palette) {
        let real = self.mode == crate::config::Capa::Automatica
            && matches!(self.picker.as_ref().map(|x| x.protocol_type()), Some(ProtocolType::Kitty | ProtocolType::Sixel | ProtocolType::Iterm2));
        let p = p.filter(|_| self.mode != crate::config::Capa::Desligada);
        match p {
            Some(c) if real => self.draw(f, r, Some(c), pal),
            Some(_) if self.picker.is_none() => cover_placeholder(f.buffer_mut(), r, pal),
            Some(c) => {
                if !self.thumb(f.buffer_mut(), r, c) {
                    cover_placeholder(f.buffer_mut(), r, pal);
                }
            }
            None => cover_placeholder(f.buffer_mut(), r, pal),
        }
    }
    /// Miniatura (meio-blocos) de uma capa. Devolve false se não houver capa.
    pub fn thumb(&mut self, buf: &mut Buffer, r: Rect, p: &Path) -> bool {
        // um pixel por coluna e dois por linha (meio-bloco ▀)
        let (w, h) = (r.width.max(1), (r.height * 2).max(1));
        let key = (p.to_path_buf(), w, h);
        if !self.thumbs.contains_key(&key) {
            if self.thumbs.len() > 400 {
                self.thumbs.clear();
            }
            let t = image::open(p).ok().map(|i| {
                let i = i.resize_exact(w as u32, h as u32, image::imageops::FilterType::Triangle).to_rgb8();
                (i.pixels().map(|px| Rgb(px[0], px[1], px[2])).collect::<Vec<_>>(), w as usize, h as usize)
            });
            self.thumbs.insert(key.clone(), t);
        }
        match self.thumbs.get(&key).and_then(|x| x.as_ref()) {
            Some((px, w, h)) => {
                halfblock(buf, r, px, *w, *h);
                true
            }
            None => false,
        }
    }
}

/// Retângulo para uma capa quadrada que caiba em `r`, centralizada.
pub fn square(r: Rect, ratio: f32) -> Rect {
    let h_from_w = (r.width as f32 / ratio).floor() as u16;
    let (w, h) = if h_from_w <= r.height { (r.width, h_from_w) } else { (((r.height as f32) * ratio).round() as u16, r.height) };
    Rect { x: r.x + (r.width - w.min(r.width)) / 2, y: r.y, width: w.min(r.width), height: h.max(1) }
}

pub fn compact(a: Rect) -> bool {
    a.width < 100 || a.height < 30
}

pub fn draw(app: &mut App, covers: &mut Covers, f: &mut Frame) {
    app.hits.clear();
    covers.mode = app.cfg.capa;
    let area = f.area();
    background(f.buffer_mut(), area);
    // estrelinhas primeiro: o que vem depois (texto, painéis, capas) fica por cima
    stars(f.buffer_mut(), area);
    // abaixo de 30×5 nem o mini player cabe
    if area.width < 30 || area.height < 5 {
        too_small(f.buffer_mut(), area, &app.palette);
        app.render.adapt(f.buffer_mut());
        return;
    }
    app.fit_window(area.width, area.height);
    if app.gate.is_some() && !app.mini_auto {
        gate::draw(app, f);
        app.render.adapt(f.buffer_mut());
        return;
    }
    if app.mini || app.mini_auto {
        mini::draw(app, covers, f, area);
        if !app.mini_auto {
            // em cima da moldura, sem cobrir o canto
            let s = status(app);
            let w = width(&s);
            put(f.buffer_mut(), area.right().saturating_sub(w + 5), area.y, w, &s, fg(app.palette.accent2.mix(theme::WHITE, 0.35)));
        }
        if let Some((t, _)) = &app.toast {
            toast(f.buffer_mut(), area, t, &app.palette);
        }
        if app.modal.is_some() {
            modal::draw(app, f, area);
        }
        app.render.adapt(f.buffer_mut());
        return;
    }
    if app.screen == Screen::Tocando && app.layout == Layout::Zen {
        // só o céu, a capa e o nome da música
        now::zen(app, covers, f, area);
        if let Some((t, _)) = &app.toast {
            toast(f.buffer_mut(), area, t, &app.palette);
        }
        if app.modal.is_some() {
            modal::draw(app, f, area);
        }
        app.render.adapt(f.buffer_mut());
        return;
    }
    header(app, f.buffer_mut(), Rect { height: 1, ..area });
    let body = Rect { x: area.x, y: area.y + 2, width: area.width, height: area.height.saturating_sub(4) };
    match app.screen {
        Screen::Tocando => now::draw(app, covers, f, body),
        Screen::Biblioteca => library::draw(app, covers, f, body),
        Screen::Fila => lists::queue(app, covers, f, body),
        Screen::Busca => lists::search(app, covers, f, body),
        Screen::Playlists => lists::playlists(app, covers, f, body),
        Screen::Estatisticas => stats::draw(app, f, body),
        Screen::Equalizador => eq::draw(app, f, body),
        Screen::Config => settings::draw(app, f, body),
        Screen::Ajuda => settings::help(app, f, body),
    }
    footer(app, f.buffer_mut(), Rect { y: area.bottom() - 1, height: 1, ..area });
    if let Some((t, _)) = &app.toast {
        toast(f.buffer_mut(), area, t, &app.palette);
    }
    if app.modal.is_some() {
        modal::draw(app, f, area);
    }
    app.render.adapt(f.buffer_mut());
}

/// Cor do fundo em (x, y): #070B18 com um brilho azul no topo.
fn bg_at(a: Rect, x: u16, y: u16) -> Rgb {
    let cx = a.width as f32 / 2.0;
    let dy = y as f32 / 9.0;
    let dx = ((x as f32 - cx) / (a.width as f32 * 0.55)).abs();
    let g = ((1.0 - dy).max(0.0)).powf(1.6) * (1.0 - dx.min(1.0)).powf(0.8);
    theme::BG.mix(theme::GLOW, g * 0.9)
}

fn background(buf: &mut Buffer, a: Rect) {
    for y in a.top()..a.bottom() {
        for x in a.left()..a.right() {
            buf[(x, y)].set_symbol(" ").set_bg(bg_at(a, x, y).c()).set_fg(theme::TEXT.c());
        }
    }
}

/// Estrelinhas bem apagadas (✦ · ˚) só nos espaços vazios do fundo.
fn stars(buf: &mut Buffer, a: Rect) {
    for y in a.top()..a.bottom() {
        for x in a.left()..a.right() {
            let h = util::fnv(&[(x & 0xff) as u8, (x >> 8) as u8, (y & 0xff) as u8, 0x5d]) % 1000;
            if h >= 14 {
                continue;
            }
            let cell = &mut buf[(x, y)];
            let (s, c) = match h % 3 {
                0 => ("✦", theme::STAR.mix(theme::BG, 0.78)),
                1 => ("·", theme::STAR.mix(theme::BG, 0.6)),
                _ => ("˚", theme::STAR.mix(theme::BG, 0.7)),
            };
            cell.set_symbol(s).set_fg(c.c());
        }
    }
}

fn too_small(buf: &mut Buffer, a: Rect, p: &theme::Palette) {
    let y = a.y + a.height / 2;
    let msg = t!("Aumente a janela");
    let x = a.x + a.width.saturating_sub(width(msg) + 2) / 2;
    put_grad(buf, x, y.saturating_sub(1), a.width, &format!("✦ {msg}"), |t| p.grad3(t), true);
    let sub = tf!("mínimo 30×5 · agora {}×{}", a.width, a.height);
    put(buf, a.x + a.width.saturating_sub(width(&sub)) / 2, y + 1, a.width, &sub, fg(theme::MUTED));
}

/// Avisos do cabeçalho: timer para dormir, filtro de favoritas e mudo.
fn status(app: &App) -> String {
    let mut v = vec![];
    if let Some(t) = app.timer_left() {
        v.push(format!("☾ {}", util::fmt_dur(t.ceil())));
    }
    if app.so_favoritas {
        v.push(t!("só ♥").to_string());
    }
    if app.mudo {
        v.push(t!("mudo").to_string());
    }
    v.join(" · ")
}

fn header(app: &mut App, buf: &mut Buffer, r: Rect) {
    let p = app.palette;
    let mut x = r.x + 1;
    x += put_grad(buf, x, r.y, 9, "✦ SIDERA", |t| theme::PALE.mix(p.accent, (t * 1.6).min(1.0)).mix(p.accent2, ((t - 0.5) * 2.0).max(0.0)), true);
    x += put(buf, x, r.y, 8, " música", fg(theme::DIM));
    x += put(buf, x, r.y, 3, " ┃ ", fg(theme::DIM));
    // lado direito: total de músicas e relógio
    let total = if app.tracks.is_empty() { String::new() } else { format!("{} ", util::plural(app.tracks.len(), t!("música"), t!("músicas"))) };
    let st = status(app);
    let clock = if st.is_empty() { util::local_hm() } else { format!("{st} · {}", util::local_hm()) };
    let right_full = format!("{total}· {clock} ");
    // abas: tenta nomes completos, depois curtos, depois só a ativa
    let avail_full = r.right().saturating_sub(x + width(&right_full) + 1);
    let avail_clock = r.right().saturating_sub(x + width(&clock) + 2);
    // largura exata das abas: ativa = ◖ label ◗; inativa = " F2" + " Nome "; separador "·"
    let tab_w = |short: bool, only_active: bool| -> u16 {
        let n = SCREENS.len() as u16;
        SCREENS
            .iter()
            .map(|(s, k, full, sh)| {
                let name = crate::lingua::t(if only_active && *s != app.screen { "" } else if short { sh } else { full });
                if *s == app.screen {
                    width(k) + 1 + width(name) + 4
                } else {
                    1 + width(k) + if name.is_empty() { 1 } else { width(name) + 2 }
                }
            })
            .sum::<u16>()
            + n
            - 1
    };
    let (short, only, show_total) = if tab_w(false, false) <= avail_full {
        (false, false, true)
    } else if tab_w(false, false) <= avail_clock {
        (false, false, false)
    } else if tab_w(true, false) <= avail_clock {
        (true, false, false)
    } else {
        (true, true, false)
    };
    for (i, (s, k, full, sh)) in SCREENS.iter().enumerate() {
        let n = crate::lingua::t(if only && *s != app.screen { "" } else if short { sh } else { full });
        let label = if n.is_empty() { k.to_string() } else { format!("{k} {n}") };
        let start = x;
        if *s == app.screen {
            x += pill(buf, x, r.y, &format!(" {label} "), &p, r.right().saturating_sub(x));
        } else {
            x += put(buf, x, r.y, 4, &format!(" {k}"), fg(p.accent.mix(theme::BG, 0.25)));
            if !n.is_empty() {
                x += put(buf, x, r.y, 30, &format!(" {n} "), fg(theme::MUTED));
            } else {
                x += put(buf, x, r.y, 1, " ", fg(theme::MUTED));
            }
        }
        app.hits.push((Rect { x: start, y: r.y, width: x - start, height: 1 }, Hit::Tab(*s)));
        if i + 1 < SCREENS.len() && x < r.right() {
            x += put(buf, x, r.y, 2, "·", fg(theme::DIM));
        }
    }
    let right = if show_total { right_full } else { format!("{clock} ") };
    let rx = r.right().saturating_sub(width(&right));
    if rx > x {
        put(buf, rx, r.y, width(&right), &right, fg(theme::MUTED));
        if !st.is_empty() {
            let sx = rx + width(&right) - width(&clock) - 1;
            put(buf, sx, r.y, width(&st), &st, fg(p.accent2.mix(theme::WHITE, 0.35)).add_modifier(Modifier::BOLD));
        }
    }
    // linha fina embaixo do cabeçalho
    let y = r.y + 1;
    if y < buf.area.bottom() {
        for xx in r.left()..r.right() {
            let t = xx as f32 / r.width.max(1) as f32;
            let c = theme::BG.mix(p.grad2(t), 0.22 * (1.0 - (t - 0.5).abs() * 1.4).max(0.15));
            buf[(xx, y)].set_symbol("─").set_fg(c.c());
        }
    }
}

/// Junta duas teclas com o mesmo modificador: "Shift+←" e "Shift+→" viram "Shift+←→".
pub fn pair(a: &str, b: &str) -> String {
    match (a.rfind('+'), b.rfind('+')) {
        (Some(i), Some(j)) if i + 1 < a.len() && j + 1 < b.len() && a[..=i] == b[..=j] => format!("{}{}", a, &b[j + 1..]),
        _ if a.chars().chain(b.chars()).any(|c| c.is_alphanumeric()) => format!("{a} {b}"),
        _ => format!("{a}{b}"),
    }
}

/// Dicas de teclas de cada tela (ação ou tecla fixa, descrição).
fn hints(app: &App) -> Vec<(String, &'static str)> {
    let tty = app.report.tty;
    let k = |a: Action| if tty { app.keys.label_simple(a) } else { app.keys.label(a) };
    let kp = |a: Action, b: Action| pair(&k(a), &k(b));
    let mut v: Vec<(String, &'static str)> = vec![];
    match app.screen {
        Screen::Biblioteca => {
            v.push((k(Action::Tocar), n!("tocar")));
            v.push((k(Action::PorNaFila), n!("fila")));
            v.push((k(Action::TocarASeguir), n!("a seguir")));
            v.push((k(Action::AdicionarPlaylist), n!("playlist")));
            v.push((k(Action::AbaSeguinte), n!("aba")));
            v.push((k(Action::FiltrarBiblioteca), n!("filtrar")));
            v.push((k(Action::SoFavoritas), n!("só ♥")));
            v.push((k(Action::EditarTags), n!("editar")));
        }
        Screen::Fila => {
            v.push((k(Action::Remover), n!("tirar")));
            v.push((k(Action::Desfazer), n!("desfazer")));
            v.push((kp(Action::DescerItem, Action::SubirItem), n!("mover")));
            v.push((k(Action::LimparFila), n!("limpar")));
            v.push((k(Action::SalvarFila), n!("salvar")));
            v.push((k(Action::IrParaAtual), n!("atual")));
        }
        Screen::Busca if app.search_edit => {
            v.push(("Enter".into(), n!("ver os resultados")));
            v.push(("Ctrl+H".into(), n!("apagar letra")));
            v.push(("Ctrl+X".into(), n!("limpar")));
        }
        Screen::Busca => {
            v.push((k(Action::Busca), n!("digitar")));
            v.push((k(Action::Tocar), n!("tocar/abrir")));
            v.push((k(Action::PorNaFila), n!("fila")));
            v.push((k(Action::TocarASeguir), n!("a seguir")));
            v.push((k(Action::AdicionarPlaylist), n!("playlist")));
        }
        Screen::Playlists => {
            v.push((k(Action::NovaPlaylist), n!("nova")));
            v.push((k(Action::EditarTags), if app.pl_focus == crate::app::Focus::Left { n!("renomear") } else { n!("editar") }));
            v.push((k(Action::Remover), if app.pl_focus == crate::app::Focus::Left { n!("excluir") } else { n!("tirar") }));
            v.push((k(Action::Desfazer), n!("desfazer")));
            v.push((kp(Action::DescerItem, Action::SubirItem), n!("mover")));
            v.push((k(Action::ImportarPlaylist), n!("importar")));
            v.push((k(Action::ExportarPlaylist), n!("exportar")));
        }
        Screen::Estatisticas => v.push((k(Action::Remover), n!("apagar histórico"))),
        Screen::Equalizador => {
            v.push((k(Action::Tocar), n!("ligar")));
            v.push((k(Action::AbaSeguinte), n!("predefinição")));
            v.push((kp(Action::PaginaCima, Action::PaginaBaixo), n!("3 dB")));
            v.push((k(Action::Remover), n!("zerar banda")));
            v.push((k(Action::SalvarFila), n!("salvar")));
            v.push((k(Action::LimparFila), n!("excluir")));
        }
        Screen::Config => {
            v.push((k(Action::Tocar), n!("mudar")));
            v.push((pair(&k(Action::Fechar), &k(Action::Abrir)), n!("ajustar")));
            v.push((k(Action::AbaSeguinte), n!("seção")));
            v.push((k(Action::Remover), if app.set_section == 7 { n!("tecla padrão") } else { n!("remover") }));
        }
        Screen::Tocando if app.letra_aberta() => {
            v.push((pair(&k(Action::Baixo), &k(Action::Cima)), n!("linha")));
            v.push((k(Action::Tocar), if app.letra.as_ref().is_some_and(|l| l.letra.is_some()) { n!("ir ao trecho") } else { n!("escolher letra") }));
            v.push((k(Action::Letra), n!("esconder")));
            v.push((k(Action::IrParaAtual), n!("seguir")));
            v.push((k(Action::EscolherLetra), n!("arquivo")));
            v.push((k(Action::ProximoLayout), n!("layout")));
        }
        Screen::Tocando => {
            v.push((k(Action::TocarPausar), n!("tocar/pausar")));
            v.push((k(Action::ProximoLayout), n!("layout")));
            if app.layout == Layout::Centralizado {
                v.push((k(Action::PainelFila), if app.cfg.painel_fila { n!("fechar painel") } else { n!("fila") }));
                if app.cfg.painel_fila {
                    v.push((k(Action::AbaSeguinte), n!("aba")));
                    v.push((k(Action::Tocar), if app.painel_aba == crate::app::Aba::Fila { n!("tocar") } else { n!("ouvir") }));
                }
            }
            if app.layout == Layout::Palco {
                v.push((k(Action::Visualizador), n!("barras/ondas")));
            }
            v.push((pair(&k(Action::Anterior), &k(Action::Proxima)), n!("música")));
            v.push((pair(&k(Action::Voltar10), &k(Action::Avancar10)), "10 s"));
            v.push((kp(Action::VolumeMenos, Action::VolumeMais), n!("volume")));
            v.push((k(Action::Letra), n!("letra")));
            v.push((k(Action::Favoritar), "♥"));
            v.push((k(Action::Timer), n!("timer")));
        }
        Screen::Ajuda => v.push((pair(&k(Action::Baixo), &k(Action::Cima)), n!("rolar"))),
    }
    // sempre à vista, mesmo quando o rodapé não cabe inteiro
    let at = v.len().min(3);
    v.insert(at, (k(Action::Paleta), n!("comandos")));
    v.insert(at + 1, (k(Action::Ajuda), n!("ajuda")));
    v.push((if tty { "1–9".to_string() } else { kp(Action::TelaAnterior, Action::TelaSeguinte) }, n!("telas")));
    v.push((k(Action::Sair), n!("sair")));
    v.into_iter().map(|(k, d)| (k, crate::lingua::t(d))).collect()
}

fn footer(app: &mut App, buf: &mut Buffer, r: Rect) {
    let p = app.palette;
    let motto = t!("solitude entre as estrelas ✦");
    let seletor = if app.screen == Screen::Tocando { Some(largura_seletor(app.layout, r.width < 110)) } else { None };
    let room = r.width.saturating_sub(seletor.unwrap_or(width(motto)) + 3);
    let mut x = r.x + 1;
    for (k, d) in hints(app) {
        let need = width(&k) + 2 + width(d) + 3;
        if x + need > r.x + room {
            break;
        }
        x += keycap(buf, x, r.y, &k, &p);
        x += put(buf, x + 1, r.y, width(d) + 1, d, fg(theme::MUTED)) + 3;
    }
    if let Some(w) = seletor {
        seletor_de_layout(app, buf, r.right().saturating_sub(w + 1), r.y, r.width < 110);
        return;
    }
    if r.width > width(motto) + 30 {
        put(buf, r.right() - width(motto) - 1, r.y, width(motto), motto, fg(theme::DIM).add_modifier(Modifier::ITALIC));
    }
}

/// "layout Clássico · Centralizado · ◖ Letra ◗ · Palco · Zen" (numa janela estreita, só o ativo).
fn largura_seletor(ativo: Layout, curto: bool) -> u16 {
    if curto {
        return 7 + width(ativo.nome()) + 4;
    }
    7 + Layout::TODOS.iter().map(|l| width(l.nome())).sum::<u16>() + 4 + 3 * 4
}
fn seletor_de_layout(app: &mut App, buf: &mut Buffer, x: u16, y: u16, curto: bool) {
    let p = app.palette;
    let mut x = x + put(buf, x, y, 7, "layout ", fg(theme::DIM));
    for (i, l) in Layout::TODOS.into_iter().filter(|l| !curto || *l == app.layout).enumerate() {
        if i > 0 {
            x += put(buf, x, y, 3, " · ", fg(theme::DIM));
        }
        let w = if l == app.layout { pill(buf, x, y, &format!(" {} ", l.nome()), &p, 20) } else { put(buf, x, y, 14, l.nome(), fg(theme::MUTED)) };
        app.hits.push((Rect { x, y, width: w, height: 1 }, Hit::Layout(l)));
        x += w;
    }
}

fn toast(buf: &mut Buffer, a: Rect, t: &str, p: &theme::Palette) {
    let w = (width(t) + 6).min(a.width.saturating_sub(4));
    let r = Rect { x: a.x + (a.width - w) / 2, y: a.bottom().saturating_sub(4), width: w, height: 3 };
    let inner = panel(buf, r, p, None, false, true);
    put(buf, inner.x, inner.y, inner.width, t, Style::default().fg(theme::TEXT.c()));
}

/// Mini barra "tocando agora" (Biblioteca e outras telas).
pub fn mini_player(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let inner = panel(f.buffer_mut(), r, &p, None, false, true);
    if inner.height == 0 {
        return;
    }
    let buf = f.buffer_mut();
    let Some(t) = app.now.clone() else {
        put(buf, inner.x, inner.y, inner.width, t!("Nada tocando · Enter toca o item selecionado"), fg(theme::MUTED));
        return;
    };
    let th = inner.height.min(2);
    let tw = (th as f32 * covers.font_ratio()).round() as u16;
    let cr = Rect { x: inner.x, y: inner.y, width: tw, height: th };
    covers.mini(f, cr, t.info.cover.as_deref(), &p);
    let buf = f.buffer_mut();
    let x = cr.right() + 2;
    let info_w = (inner.width / 3).max(20).min(inner.right().saturating_sub(x));
    put_grad(buf, x, inner.y, info_w, &t.info.title, |s| p.grad3(0.1 + s * 0.8), true);
    if inner.height > 1 {
        put(buf, x, inner.y + 1, info_w, &format!("{} ◆ {}", crate::lingua::artista(&t.info.artist), t.info.album), fg(theme::MUTED));
    }
    // visualizador pequeno
    let vx = x + info_w + 2;
    let vw = 16.min(inner.right().saturating_sub(vx));
    if vw > 4 && app.cfg.visualizador_ligado {
        let n = vw as usize;
        let bars: Vec<f32> = (0..n).map(|i| app.viz.bars.get(i * app.viz.bars.len().max(1) / n).copied().unwrap_or(0.0)).collect();
        viz_bars(buf, Rect { x: vx, y: inner.y, width: vw, height: inner.height.min(2) }, Rect::default(), &bars, &p, 1, 0);
    }
    // tempo e ⏸
    let bx = vx + vw + 2;
    let pos = app.player.shared.pos();
    let dur = app.duration();
    let ts = format!("{} / {}", util::fmt_dur(pos), util::fmt_dur(dur));
    let btn = if app.is_playing() { " ⏸ " } else { " ▶ " };
    let bar_w = inner.right().saturating_sub(bx + width(&ts) + 8);
    if bar_w > 6 {
        let br = Rect { x: bx, y: inner.y, width: bar_w, height: 1 };
        progress(buf, br, if dur > 0.0 { pos / dur } else { 0.0 }, &p, true);
        app.hits.push((br, Hit::Seek));
        put(buf, bx + bar_w + 1, inner.y, width(&ts), &ts, fg(theme::MUTED));
    }
    let px = inner.right().saturating_sub(4);
    let w = pill(buf, px, inner.y, btn, &p, 5);
    app.hits.push((Rect { x: px, y: inner.y, width: w, height: 1 }, Hit::Btn(crate::app::Btn::PlayPause)));
}

/// Ajusta a rolagem para o item selecionado ficar visível.
pub fn scroll_to(sel: usize, scroll: &mut usize, h: usize) {
    if h == 0 {
        return;
    }
    if sel < *scroll {
        *scroll = sel;
    } else if sel >= *scroll + h {
        *scroll = sel + 1 - h;
    }
}

/// Linha de lista selecionada: barra em degradê.
pub fn sel_bar(buf: &mut Buffer, r: Rect, p: &theme::Palette, focused: bool) {
    let a = if focused { 0.55 } else { 0.25 };
    for x in r.left()..r.right() {
        let t = (x - r.left()) as f32 / r.width.max(1) as f32;
        let c = theme::PANEL.mix(p.grad2(t), a * (1.0 - t * 0.7));
        buf[(x, r.y)].set_bg(c.c());
    }
    if focused {
        let bx = r.x.saturating_sub(1).max(buf.area.x);
        buf[(bx, r.y)].set_symbol("▌").set_fg(p.accent.mix(theme::WHITE, 0.3).c());
    }
}

/// Linha alternada (listas de músicas).
pub fn zebra(buf: &mut Buffer, r: Rect, i: usize) {
    if i % 2 == 1 {
        for x in r.left()..r.right() {
            buf[(x, r.y)].set_bg(theme::ROW.c());
        }
    }
}

/// Linha de música genérica: ▶/número · título · artista · ♥ · duração.
pub fn track_row(app: &App, buf: &mut Buffer, r: Rect, idx: usize, num: Option<usize>, show_album: bool) {
    let playing = app.now.as_ref().is_some_and(|n| n.id == app.tracks[idx].id);
    track_row_as(app, buf, r, idx, num, show_album, playing);
}

/// Igual, dizendo se esta linha é a que toca (na fila, a mesma música pode aparecer mais de uma vez).
pub fn track_row_as(app: &App, buf: &mut Buffer, r: Rect, idx: usize, num: Option<usize>, show_album: bool, playing: bool) {
    let p = app.palette;
    let t = &app.tracks[idx];
    let mut x = r.x;
    // sem número (busca), o ▶ vai para perto da duração, para não desalinhar a coluna
    let lead = match num {
        Some(n) if !playing => format!("{n:>2}"),
        Some(_) => "▶".to_string(),
        None => String::new(),
    };
    if !lead.is_empty() {
        put(buf, x, r.y, 3, &format!("{lead:>2}"), fg(if playing { p.accent.mix(theme::WHITE, 0.3) } else { theme::DIM }));
        x += 4;
    }
    let dur = util::fmt_dur(t.info.duration);
    let fav = app.favorites.contains(&t.key());
    let right_w = width(&dur) + if num.is_none() { 5 } else { 3 };
    let avail = r.right().saturating_sub(x + right_w);
    let (tw, aw) = if avail > 40 { (avail * 55 / 100, avail * 45 / 100) } else { (avail, 0) };
    let title_st = if playing { fg(p.accent.mix(theme::WHITE, 0.35)).add_modifier(Modifier::BOLD) } else { fg(theme::TEXT) };
    put(buf, x, r.y, tw.saturating_sub(1), &t.info.title, title_st);
    if aw > 3 {
        let s = if show_album { format!("{} · {}", crate::lingua::artista(&t.info.artist), t.info.album) } else { crate::lingua::artista(&t.info.artist).to_string() };
        put(buf, x + tw, r.y, aw.saturating_sub(1), &s, fg(theme::MUTED));
    }
    if fav {
        put(buf, r.right() - right_w, r.y, 1, "♥", fg(theme::PINK));
    }
    if playing && num.is_none() {
        put(buf, (r.right() - right_w).saturating_sub(2), r.y, 1, "▶", fg(p.accent.mix(theme::WHITE, 0.3)));
    }
    put(buf, r.right() - width(&dur), r.y, width(&dur), &dur, fg(theme::MUTED));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics::{Origem, parse};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn quadro(app: &mut App, w: u16, h: u16) -> Buffer {
        let mut covers = Covers::new(Some(Picker::halfblocks()));
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| draw(app, &mut covers, f)).unwrap().buffer.clone()
    }
    fn linhas(b: &Buffer) -> Vec<String> {
        // letra larga (chinês, japonês) ocupa duas células: a segunda não entra no texto
        let larga = |x: u16, y: u16| x > 0 && unicode_width::UnicodeWidthStr::width(b[(x - 1, y)].symbol()) == 2;
        (0..b.area.height).map(|y| (0..b.area.width).filter(|x| !larga(*x, y)).map(|x| b[(x, y)].symbol()).collect()).collect()
    }
    fn tem(b: &Buffer, s: &str) -> bool {
        linhas(b).iter().any(|l| l.contains(s))
    }

    /// Desenha tudo em muitos tamanhos: nada pode estourar a tela.
    #[test]
    fn todos_os_layouts_em_todos_os_tamanhos() {
        for estado in 0..4 {
            let (mut app, _c) = App::teste();
            app.screen = Screen::Tocando;
            if estado > 0 {
                app.play_indices(&[0, 1, 2, 3, 4, 5], 1);
            }
            if estado == 2 {
                app.texto_grande = true;
                let l = parse("[00:00.00]Uma linha bem comprida da música, que precisa quebrar em duas ou mais linhas na tela\n[00:05.00]日本語\n[00:09.00]fim");
                app.letra = Some(crate::app::LetraAtual { track: app.tracks[1].id, carregando: false, letra: Some((l, Origem::App)), sel: None });
            }
            if estado == 3 {
                app.painel_aba = crate::app::Aba::Playlists;
                app.cfg.visualizador = crate::config::Visual::Ondas;
                app.cfg.letra = true;
            }
            for l in Layout::TODOS {
                app.layout = l;
                for (w, h) in [(30, 5), (31, 14), (30, 60), (45, 22), (59, 19), (60, 20), (61, 90), (79, 25), (80, 60), (99, 29), (100, 30), (120, 100), (140, 36), (200, 50), (300, 80), (240, 20)] {
                    for compacto in [true, false] {
                        app.fit_window(w, h);
                        app.mini = compacto;
                        app.mini_sozinho = false;
                        quadro(&mut app, w, h);
                    }
                }
            }
        }
    }

    #[test]
    fn rodape_mostra_os_layouts_e_o_zen_nao() {
        let (mut app, _c) = App::teste();
        app.screen = Screen::Tocando;
        app.play_indices(&[0, 1], 0);
        let b = quadro(&mut app, 160, 45);
        assert!(tem(&b, "layout ◖ Clássico ◗ · Centralizado · Letra · Palco · Zen"));
        app.set_layout(Layout::Zen);
        let b = quadro(&mut app, 160, 45);
        assert!(!tem(&b, "Biblioteca") && !tem(&b, "╭") && !tem(&b, "tocar/pausar"));
        assert!(tem(&b, "solitude entre as estrelas ✦") && tem(&b, "Shift M · layout   ? · teclas"));
    }

    #[test]
    fn painel_mostra_a_origem_e_fecha() {
        let (mut app, _c) = App::teste();
        app.screen = Screen::Tocando;
        app.set_layout(Layout::Centralizado);
        let it = vec![crate::playlists::Item::from_track(&app.tracks[2])];
        app.store.add("Madrugada".into(), it);
        app.play_playlist(crate::app::AUTO_PLAYLISTS.len(), 0);
        let b = quadro(&mut app, 160, 45);
        assert!(tem(&b, "tocando da playlist Madrugada") && tem(&b, "▶ ouvir") && tem(&b, "P L A Y L I S T S"));
        app.cfg.painel_fila = false;
        assert!(!tem(&quadro(&mut app, 160, 45), "▶ ouvir"));
    }

    #[test]
    fn compacto_segue_o_formato_e_o_alt_m() {
        let (mut app, _c) = App::teste();
        app.play_indices(&[0], 0);
        // entra sozinho e sai sozinho
        assert!(tem(&quadro(&mut app, 80, 60), "✦ SIDERA música"));
        assert!(app.mini && app.mini_sozinho);
        assert!(tem(&quadro(&mut app, 90, 24), "Sidera Música"));
        quadro(&mut app, 160, 45);
        assert!(!app.mini);
        // ligado com Alt+M: só sai com Alt+M
        app.act(Action::MiniPlayer);
        quadro(&mut app, 80, 60);
        quadro(&mut app, 160, 45);
        assert!(app.mini);
        app.act(Action::MiniPlayer);
        assert!(!app.mini);
    }

    /// Todas as telas em todas as línguas: não estoura, e o que foi traduzido aparece.
    /// SIDERA_TELAS=pasta grava cada tela em texto, para ler.
    #[test]
    fn todas_as_telas_em_todas_as_linguas() {
        let pasta = std::env::var("SIDERA_TELAS").ok();
        for (cod, _) in crate::lingua::opcoes().into_iter().filter(|x| x.0 != "sidera") {
            crate::lingua::usar(&cod);
            let (mut app, _c) = App::teste();
            app.play_indices(&[0, 1, 2], 1);
            for (s, tecla, nome, _) in SCREENS {
                app.screen = s;
                app.mini = false;
                let secoes = if s == Screen::Config { crate::input::SETTINGS.len() } else { 1 };
                for i in 0..secoes {
                    app.set_section = i;
                    for (w, h) in [(60, 20), (100, 30), (160, 45), (240, 70)] {
                        let b = quadro(&mut app, w, h);
                        if w == 240 {
                            assert!(tem(&b, crate::lingua::t(nome)), "{cod}: {nome}");
                        }
                        if let (Some(p), 160) = (&pasta, w) {
                            std::fs::write(format!("{p}/{cod}-{tecla}-{i}.txt"), linhas(&b).join("\n")).unwrap();
                        }
                    }
                }
            }
            crate::lingua::usar("pt");
        }
    }

    /// A última linha de F9 › Aparência é o idioma, e dá para chegar nela e trocar pelo teclado.
    #[test]
    fn idioma_troca_pelo_teclado() {
        let (mut app, _c) = App::teste();
        app.cfg.idioma = "pt".into();
        app.screen = Screen::Config;
        app.set_section = 1;
        app.set_focus = crate::app::Focus::Right;
        app.act(Action::Fim);
        assert!(linhas(&quadro(&mut app, 160, 45)).iter().any(|l| l.contains("▌ ") && l.contains("Idioma")));
        for _ in 0..40 {
            app.act(Action::Abrir);
            if app.cfg.idioma == "en" {
                break;
            }
        }
        assert_eq!(app.cfg.idioma, "en");
        assert!(tem(&quadro(&mut app, 160, 45), "Language"));
        crate::lingua::usar("pt");
    }
}
