// Peças do player usadas em Tocando agora e no modo compacto: capa com o visualizador colado embaixo,
// título, etiquetas, barra de tempo, controles e volume, além da conta de alturas de uma coluna.
use super::Covers;
use super::widgets::*;
use crate::app::{App, Btn, Hit};
use crate::config::{Repetir, Visual};
use crate::keys::Action;
use crate::library::Track;
use crate::theme::{self, Rgb};
use crate::util;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use std::sync::atomic::Ordering;

/// Alturas de uma coluna com capa, visualizador e linhas de texto, já centralizada em `h` linhas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pilha {
    /// linhas livres antes da capa
    pub topo: u16,
    pub capa_w: u16,
    pub capa_h: u16,
    pub viz: u16,
    pub refl: u16,
    /// linhas em branco entre os grupos de texto
    pub esp: u16,
}

pub struct Medidas {
    pub h: u16,
    /// limites da capa
    pub capa_w: u16,
    pub capa_h: u16,
    pub ratio: f32,
    /// linhas de texto e espaços entre os grupos delas
    pub linhas: u16,
    pub vaos: u16,
    pub viz: bool,
    /// maior espaço entre os grupos quando sobra altura
    pub esp_max: u16,
}

pub fn pilha(m: Medidas) -> Pilha {
    // apertado: sem linhas em branco, para sobrar capa
    let mut esp = u16::from(m.h >= m.linhas + m.vaos + 12);
    let resta = m.h.saturating_sub(m.linhas + esp * m.vaos + esp);
    let mut viz = if m.viz && resta >= 5 { (m.h / 9).clamp(1, 5) } else { 0 };
    let mut refl = if viz > 1 { viz / 2 } else { 0 };
    let resta = resta - viz - refl;
    let mut capa_h = resta.min(m.capa_h).min((m.capa_w as f32 / m.ratio).floor() as u16);
    if capa_h < 3 {
        capa_h = 0;
    }
    let mut folga = resta - capa_h;
    // o que sobra vai para o visualizador, depois para os espaços; o resto centraliza
    if viz > 0 {
        let mais = folga.min((m.h / 3).saturating_sub(viz + refl));
        let total = viz + refl + mais;
        refl = if total > 2 { total / 3 } else { 0 };
        viz = total - refl;
        folga -= mais;
    }
    if m.vaos > 0 && esp > 0 {
        let mais = (folga / m.vaos).min(m.esp_max.saturating_sub(esp));
        esp += mais;
        folga -= mais * m.vaos;
    }
    Pilha { topo: folga / 2 + u16::from(m.h >= m.linhas + m.vaos + 12), capa_w: (capa_h as f32 * m.ratio).round() as u16, capa_h, viz, refl, esp }
}

/// Desenha a capa com brilho, no meio de `r`, e o visualizador colado embaixo. Devolve a linha seguinte.
pub fn capa_e_viz(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect, l: &Pilha, brilho: u16) -> u16 {
    let p = app.palette;
    let y = r.y + l.topo;
    let w = l.capa_w.min(r.width);
    let cr = Rect { x: r.x + (r.width - w) / 2, y, width: w, height: l.capa_h };
    if cr.height > 0 {
        glow(f.buffer_mut(), cr, r, &p, brilho);
        let cover = app.now.as_ref().and_then(|t| t.info.cover.clone());
        covers.draw(f, cr, cover.as_deref(), &p);
    }
    // um pouco mais largo que a capa
    let vw = if cr.height > 0 { (cr.width + 4).min(r.width) } else { r.width.min(48) };
    let vr = Rect { x: r.x + (r.width - vw) / 2, y: cr.bottom(), width: vw, height: l.viz };
    vis(app, f.buffer_mut(), vr, Rect { y: vr.bottom(), height: l.refl, ..vr }, 1, 1);
    vr.bottom() + l.refl
}

/// Atualiza o visualizador para `n` barras (também quando ele não aparece, para não parar no tempo).
pub fn atualiza_viz(app: &mut App, n: usize) {
    let samples: Vec<f32> = app.player.shared.viz.lock().unwrap().iter().copied().collect();
    let rate = app.player.shared.rate.load(Ordering::Relaxed) as f32;
    let playing = app.is_playing();
    app.viz.update(&samples, n.max(1), rate, playing);
}

/// Visualizador (barras ou ondas) em `r`, com o reflexo em `refl`.
pub fn vis(app: &mut App, buf: &mut Buffer, r: Rect, refl: Rect, larg: u16, vao: u16) {
    if r.width < 4 || r.height == 0 || !app.cfg.visualizador_ligado {
        return atualiza_viz(app, 24);
    }
    let p = app.palette;
    if app.cfg.visualizador == Visual::Barras {
        atualiza_viz(app, ((r.width + vao) / (larg + vao)) as usize);
        viz_bars(buf, r, refl, &app.viz.bars, &p, larg, vao);
    } else {
        atualiza_viz(app, r.width as usize / 2);
        viz_wave(buf, r, refl, &app.viz.wave, &p);
    }
}

/// Onde começa um texto de largura `w` no meio de `r`.
pub fn meio(r: Rect, w: u16) -> u16 {
    r.x + r.width.saturating_sub(w) / 2
}

pub fn put_centro(buf: &mut Buffer, r: Rect, y: u16, s: &str, st: Style) {
    put(buf, meio(r, width(s)), y, r.width, s, st);
}

/// Título em degradê, cortado com "…" se não couber.
pub fn titulo(app: &App, buf: &mut Buffer, r: Rect, y: u16, t: &Track, centro: bool) {
    let p = app.palette;
    let x = if centro { meio(r, width(&t.info.title)) } else { r.x };
    put_grad(buf, x, y, r.width, &t.info.title, |s| p.grad3(s * 0.95), true);
}

/// "artista ◆ álbum" (e o ano, se pedido).
pub fn artista(app: &App, buf: &mut Buffer, r: Rect, y: u16, t: &Track, centro: bool, ano: bool) {
    let mut v: Vec<String> = [crate::lingua::artista(&t.info.artist), &t.info.album].into_iter().filter(|s| !s.is_empty()).map(String::from).collect();
    v.extend(t.info.year.filter(|_| ano).map(|a| a.to_string()));
    let s = v.join(" ◆ ");
    let x = if centro { meio(r, width(&s)) } else { r.x };
    let w = put(buf, x, y, r.width, &s, fg(theme::MUTED.mix(theme::TEXT, 0.55)));
    for xx in x..x + w {
        if buf[(xx, y)].symbol() == "◆" {
            buf[(xx, y)].set_fg(app.palette.accent2.c());
        }
    }
}

/// Etiquetas: formato, taxa, faixa e ♥ (clicável). `curtas`: só formato e ♥.
pub fn etiquetas(app: &mut App, buf: &mut Buffer, r: Rect, y: u16, t: &Track, centro: bool, curtas: bool) {
    let p = app.palette;
    let mut v: Vec<(String, Rgb)> = vec![(t.info.format.clone(), p.accent.mix(theme::WHITE, 0.3))];
    if let Some(sr) = t.info.sample_rate {
        let khz = util::fmt_khz(sr);
        let s = match t.info.bit_depth {
            Some(b) => tf!("{} kHz · {} bits", khz, b),
            None => format!("{khz} kHz"),
        };
        if !curtas || r.width >= 44 {
            v.push((s, theme::PALE));
        }
    }
    if t.info.track_no > 0 && !curtas {
        let tot = if t.info.track_total > 0 { t.info.track_total as usize } else { app.tracks.iter().filter(|x| x.album_key() == t.album_key()).count() };
        v.push((tf!("faixa {}/{}", t.info.track_no, tot.max(t.info.track_no as usize)), theme::PALE));
    }
    v.retain(|c| !c.0.is_empty());
    let fav = app.favorites.contains(&t.key());
    v.push(if fav { (t!("♥ favorita").into(), theme::PINK) } else { (t!("♡ favoritar").into(), theme::MUTED) });
    let total = v.iter().map(|c| width(&c.0) + 3).sum::<u16>() - 1;
    let mut x = if centro { meio(r, total) } else { r.x };
    let ultimo = v.len() - 1;
    for (i, (s, c)) in v.iter().enumerate() {
        let w = chip(buf, x, y, s, *c, r.right().saturating_sub(x));
        if i == ultimo {
            app.hits.push((Rect { x, y, width: w, height: 1 }, Hit::Btn(Btn::Fav)));
        }
        x += w + 1;
    }
}

/// Tempo, barra e duração.
pub fn tempo(app: &mut App, buf: &mut Buffer, r: Rect) {
    let p = app.palette;
    let (pos, dur) = (app.player.shared.pos(), app.duration());
    let (a, b) = (util::fmt_dur(pos), util::fmt_dur(dur));
    put(buf, r.x, r.y, r.width, &a, fg(theme::TEXT));
    let w = r.width.saturating_sub(width(&a) + width(&b) + 2);
    if w >= 4 {
        let br = Rect { x: r.x + width(&a) + 1, y: r.y, width: w, height: 1 };
        progress(buf, br, if dur > 0.0 { pos / dur } else { 0.0 }, &p, true);
        app.hits.push((br, Hit::Seek));
        put(buf, r.right() - width(&b), r.y, width(&b), &b, fg(theme::MUTED));
    }
}

pub const TODOS: [Btn; 7] = [Btn::Shuffle, Btn::Prev, Btn::Back10, Btn::PlayPause, Btn::Fwd10, Btn::Next, Btn::Repeat];
pub const TRES: [Btn; 3] = [Btn::Prev, Btn::PlayPause, Btn::Next];

/// Controles ⇄ ⏮ −10 ⏸ +10 ⏭ ↻, no meio de `r` ou a partir da esquerda. O espaço entre eles acompanha
/// a largura (até `vao`). Devolve a coluna onde terminam.
pub fn controles(app: &mut App, buf: &mut Buffer, r: Rect, quais: &[Btn], centro: bool, vao: u16) -> u16 {
    let p = app.palette;
    let itens: Vec<(&str, Btn, bool)> = quais
        .iter()
        .map(|&b| match b {
            Btn::Shuffle => ("⇄", b, app.cfg.aleatorio),
            Btn::Prev => ("⏮", b, false),
            Btn::Back10 => ("−10", b, false),
            Btn::Fwd10 => ("+10", b, false),
            Btn::Next => ("⏭", b, false),
            Btn::Repeat => (if app.cfg.repetir == Repetir::Uma { "↻¹" } else { "↻" }, b, app.cfg.repetir != Repetir::Nao),
            _ => (if app.is_playing() { "⏸" } else { "▶" }, Btn::PlayPause, true),
        })
        .collect();
    let cheio: u16 = itens.iter().map(|(s, b, _)| width(s) + if *b == Btn::PlayPause { 4 } else { 0 }).sum();
    let n = itens.len() as u16 - 1;
    let vao = (r.width.saturating_sub(cheio) / n).clamp(1, vao);
    let mut x = if centro { meio(r, cheio + vao * n) } else { r.x };
    let mut fim = x;
    for (s, b, on) in itens {
        if x + width(s) > r.right() {
            break;
        }
        let ini = x;
        if b == Btn::PlayPause {
            x += pill(buf, x, r.y, &format!(" {s} "), &p, 6);
        } else {
            let c = if on { p.accent.mix(theme::WHITE, 0.25) } else if matches!(b, Btn::Shuffle | Btn::Repeat) { theme::DIM } else { theme::TEXT };
            x += put(buf, x, r.y, width(s), s, fg(c).add_modifier(Modifier::BOLD));
        }
        app.hits.push((Rect { x: ini.saturating_sub(1), y: r.y, width: x - ini + 2, height: 1 }, Hit::Btn(b)));
        fim = x;
        x += vao;
    }
    fim
}

/// Largura de `volume_em`: degraus e porcentagem.
pub const VOL_W: u16 = 13;

/// Volume em degraus e a porcentagem. Devolve a largura usada.
pub fn volume_em(app: &mut App, buf: &mut Buffer, x: u16, y: u16) -> u16 {
    volume(buf, x, y, app.cfg.volume, &app.palette);
    app.hits.push((Rect { x, y, width: 8, height: 1 }, Hit::Volume));
    let vol = if app.mudo { t!("mudo").to_string() } else { format!("{}%", (app.cfg.volume * 100.0).round()) };
    9 + put(buf, x + 9, y, 4, &vol, fg(if app.mudo { theme::PINK } else { theme::TEXT }))
}
/// "volume ▁▂▃▄▅▆▇█ 80%" no meio de `r`.
pub fn volume_centro(app: &mut App, buf: &mut Buffer, r: Rect) {
    let rot = r.width >= VOL_W + 7;
    let mut x = meio(r, VOL_W + if rot { 7 } else { 0 });
    if rot {
        x += put(buf, x, r.y, 12, t!("volume "), fg(theme::MUTED));
    }
    volume_em(app, buf, x, r.y);
}

/// Aviso de quando não há música.
pub fn nada_tocando(app: &App, buf: &mut Buffer, r: Rect, y: u16) {
    let p = app.palette;
    let s = t!("Nada tocando ainda");
    put_grad(buf, meio(r, width(s)), y, r.width, s, |t| p.grad3(t), true);
    for (i, l) in wrap(&[dica_biblioteca(app)], r.width.max(10) as usize).iter().enumerate() {
        if y + 2 + (i as u16) < r.bottom() {
            put_centro(buf, r, y + 2 + i as u16, l, fg(theme::MUTED));
        }
    }
}
pub fn dica_biblioteca(app: &App) -> String {
    tf!("Escolha uma música na Biblioteca ({}) e aperte Enter.", app.keys.label(Action::Biblioteca))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(h: u16, capa_w: u16, capa_h: u16) -> Medidas {
        Medidas { h, capa_w, capa_h, ratio: 2.0, linhas: 6, vaos: 4, viz: true, esp_max: 2 }
    }
    fn usada(p: &Pilha, linhas: u16, vaos: u16) -> u16 {
        p.capa_h + p.viz + p.refl + linhas + p.esp * vaos
    }

    #[test]
    fn a_coluna_cabe_e_fica_no_meio() {
        for h in 6..90 {
            for w in [0, 6, 20, 60, 160] {
                let p = pilha(m(h, w, u16::MAX));
                let u = usada(&p, 6, 4);
                assert!(p.topo + u <= h, "h={h} w={w}: {p:?}");
                assert!(p.capa_w <= w + 1, "{p:?}");
                // em cima e embaixo sobra quase o mesmo
                let baixo = h - u - p.topo;
                assert!(p.topo.abs_diff(baixo) <= 2, "h={h} w={w}: {} em cima e {baixo} embaixo", p.topo);
            }
        }
    }

    #[test]
    fn a_capa_respeita_os_limites() {
        let p = pilha(m(60, 40, 12));
        assert_eq!((p.capa_w, p.capa_h), (24, 12));
        // pouca largura: quem manda é ela
        assert_eq!(pilha(m(60, 20, 40)).capa_h, 10);
        // sem altura, sai a capa e ficam as linhas de texto
        assert_eq!(pilha(m(7, 40, 40)).capa_h, 0);
    }
}
