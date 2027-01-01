// Modo compacto (Alt+M ou F10). Entra sozinho abaixo de 100×30; abaixo de 60×20 é a única tela.
// A arrumação segue o formato da janela: em pé (mais alta que larga) empilha tudo; deitado põe a capa
// à esquerda. Com até 12 linhas o deitado fica como era, só com o essencial:
//
//  ╭─✦─ Sidera Música ─────────────────────────────╮
//  │ ▒▒▒▒▒▒  Título da música                      │
//  │ ▒capa▒  Artista ◆ Álbum                       │
//  │ ▒▒▒▒▒▒  ▂▃▅▇▅▃▂▁▂▃▅  (visualizador)          │
//  │ 0:42 ━━━━━━━●──────────────────────── 3:32    │
//  │ ⇄  ⏮  −10  ◖⏸◗  +10  ⏭  ↻        ▁▃▅▇ 65%     │
//  ╰───────────────────────────────────────────────╯
//   Espaço ⏯  Z B música  , . tempo  ↑ ↓ volume  Alt+M telas
use super::Covers;
use super::player::*;
use super::widgets::*;
use crate::app::App;
use crate::keys::Action;
use crate::theme;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

/// A janela é mais alta que larga? `ratio`: altura ÷ largura de uma célula (perto de 2).
pub fn em_pe(w: u16, h: u16, ratio: f32) -> bool {
    h >= 14 && h as f32 * ratio > w as f32
}

pub fn draw(app: &mut App, covers: &mut Covers, f: &mut Frame, full: Rect) {
    if em_pe(full.width, full.height, covers.font_ratio()) {
        vertical(app, covers, f, full);
    } else {
        deitado(app, covers, f, full);
    }
}

// ---------- em pé ----------
fn vertical(app: &mut App, covers: &mut Covers, f: &mut Frame, full: Rect) {
    let p = app.palette;
    let dicas = linhas_de_teclas(app, full.width.saturating_sub(2), 3);
    let r = Rect { height: full.height - dicas.len() as u16, ..full };
    let inner = panel(f.buffer_mut(), r, &p, None, true, true);
    // "✦ SIDERA música" no meio da borda de cima (a estrela do canto sai para não repetir)
    let buf = f.buffer_mut();
    let canto = buf[(r.x + 1, r.y)].fg;
    buf[(r.x + 2, r.y)].set_symbol("─").set_fg(canto);
    let x = meio(r, 17);
    put(buf, x, r.y, 1, " ", fg(theme::TEXT));
    let w = put_grad(buf, x + 1, r.y, 8, "✦ SIDERA", |t| theme::PALE.mix(p.grad2(t), (t * 1.6).min(1.0)), true);
    put(buf, x + 1 + w, r.y, 8, " música ", fg(theme::MUTED));
    teclas(app, buf, full, r.bottom(), &dicas);

    let chips = inner.height >= 16;
    let l = pilha(Medidas {
        h: inner.height,
        capa_w: (inner.width as u32 * 62 / 100) as u16,
        capa_h: (full.height as u32 * 45 / 100) as u16,
        ratio: covers.font_ratio(),
        linhas: 5 + u16::from(chips),
        vaos: 4 + u16::from(chips),
        viz: app.cfg.visualizador_ligado && app.now.is_some(),
        esp_max: 3,
    });
    let mut y = capa_e_viz(app, covers, f, inner, &l, 3) + l.esp;
    let buf = f.buffer_mut();
    let Some(t) = app.now.clone() else {
        return nada(app, buf, inner, y.min(inner.bottom().saturating_sub(3)), true);
    };
    let linha = |y| Rect { y, height: 1, ..inner };
    titulo(app, buf, inner, y, &t, true);
    artista(app, buf, inner, y + 1, &t, true, false);
    y += 2 + l.esp;
    if chips {
        etiquetas(app, buf, inner, y, &t, true, true);
        y += 1 + l.esp;
    }
    tempo(app, buf, linha(y));
    y += 1 + l.esp;
    controles(app, buf, linha(y), &TODOS, true, 4);
    y += 1 + l.esp;
    volume_centro(app, buf, linha(y));
}

// ---------- deitado ----------
fn deitado(app: &mut App, covers: &mut Covers, f: &mut Frame, full: Rect) {
    let p = app.palette;
    // uma linha embaixo para as teclas, se couber
    let dicas = if full.height >= 8 { linhas_de_teclas(app, full.width.saturating_sub(2), 1) } else { vec![] };
    let r = Rect { height: full.height - dicas.len() as u16, ..full };
    let inner = panel(f.buffer_mut(), r, &p, Some("Sidera Música"), true, true);
    teclas(app, f.buffer_mut(), full, r.bottom(), &dicas);
    if inner.width < 10 || inner.height == 0 {
        return;
    }
    if inner.height < 12 {
        return baixinho(app, covers, f, inner);
    }

    // capa à esquerda, acompanhando a janela; informações à direita; os dois no meio da altura
    let ratio = covers.font_ratio();
    let ch = inner.height.min((inner.width as f32 * 0.45 / ratio) as u16);
    let cw = (ch as f32 * ratio).round() as u16;
    let show = inner.width >= cw + 30;
    let info = if show { Rect { x: inner.x + cw + 3, width: inner.width - cw - 3, ..inner } } else { inner };
    if show {
        let cr = Rect { x: inner.x, y: inner.y + (inner.height - ch) / 2, width: cw, height: ch };
        glow(f.buffer_mut(), cr, inner, &p, 2);
        let cover = app.now.as_ref().and_then(|t| t.info.cover.clone());
        covers.draw(f, cr, cover.as_deref(), &p);
    }
    let chips = inner.height >= 15;
    let linhas = 5 + u16::from(chips);
    let l = pilha(Medidas { h: info.height, capa_w: 0, capa_h: 0, ratio, linhas, vaos: 4 + u16::from(chips), viz: app.cfg.visualizador_ligado && app.now.is_some(), esp_max: 1 });
    let buf = f.buffer_mut();
    let Some(t) = app.now.clone() else {
        atualiza_viz(app, 24);
        return nada(app, buf, info, info.y + info.height.saturating_sub(3) / 2, false);
    };
    let linha = |y| Rect { y, height: 1, ..info };
    let mut y = info.y + l.topo;
    titulo(app, buf, info, y, &t, false);
    artista(app, buf, info, y + 1, &t, false, false);
    y += 2 + l.esp;
    if chips {
        etiquetas(app, buf, info, y, &t, false, true);
        y += 1 + l.esp;
    }
    let vr = Rect { y, height: l.viz, ..info };
    vis(app, buf, vr, Rect { y: vr.bottom(), height: l.refl, ..info }, 1, 1);
    y += l.viz + l.refl + if l.viz > 0 { l.esp } else { 0 };
    tempo(app, buf, linha(y));
    y += 1 + l.esp;
    controles(app, buf, linha(y), &TODOS, false, 4);
    y += 1 + l.esp;
    let rot = put(buf, info.x, y, 12, t!("volume "), fg(theme::MUTED));
    volume_em(app, buf, info.x + rot, y);
}

/// Deitado em janelas bem baixas: só o essencial, em até 10 linhas.
fn baixinho(app: &mut App, covers: &mut Covers, f: &mut Frame, inner: Rect) {
    let p = app.palette;
    let Some(t) = app.now.clone() else {
        atualiza_viz(app, 24);
        return nada(app, f.buffer_mut(), inner, inner.y + inner.height.saturating_sub(3) / 2, false);
    };
    // capa à esquerda (só se sobrar largura para o resto)
    let h = inner.height;
    let cw = (h as f32 * covers.font_ratio()).round() as u16;
    let show_cover = h >= 3 && inner.width >= cw + 34;
    let x0 = if show_cover { inner.x + cw + 2 } else { inner.x };
    if show_cover {
        covers.mini(f, Rect { width: cw, ..inner }, t.info.cover.as_deref(), &p);
    }
    let r = Rect { x: x0, width: inner.right() - x0, ..inner };
    let linha = |y| Rect { y, height: 1, ..r };
    let buf = f.buffer_mut();
    // linhas fixas de baixo: tempo e controles; em cima: título e artista; o visualizador no meio
    let ctrl_y = inner.bottom() - 1;
    let fim = if h >= 2 { ctrl_y - 1 } else { ctrl_y };
    let mut top = inner.y;
    if h >= 3 {
        titulo(app, buf, r, top, &t, false);
        top += 1;
    }
    if h >= 4 {
        artista(app, buf, r, top, &t, false, false);
        top += 1;
    }
    let vh = fim.saturating_sub(top);
    vis(app, buf, Rect { y: top + vh.min(1).min(vh.saturating_sub(1)), height: vh - vh.min(1).min(vh.saturating_sub(1)), ..r }, Rect::default(), 1, 1);
    if h >= 2 {
        tempo(app, buf, linha(fim));
    }
    let com_vol = r.width >= 22 + 1 + VOL_W;
    let cr = Rect { width: r.width - if com_vol { VOL_W + 1 } else { 0 }, ..linha(ctrl_y) };
    controles(app, buf, cr, &TODOS, false, 3);
    if com_vol {
        volume_em(app, buf, r.right() - VOL_W, ctrl_y);
    }
}

fn nada(app: &App, buf: &mut Buffer, r: Rect, y: u16, centro: bool) {
    let p = app.palette;
    let play = tf!("{} toca a biblioteca toda", app.keys.label(Action::TocarPausar));
    let back = if app.mini_auto { t!("Para escolher, aumente a janela").to_string() } else { tf!("Para escolher, {} volta às telas", app.keys.label(Action::MiniPlayer)) };
    let x = |s: &str| if centro { meio(r, width(s)) } else { r.x };
    let t = t!("Nada tocando");
    put_grad(buf, x(t), y, r.width, t, |s| p.grad3(s), true);
    for (i, (s, c)) in [(play, theme::TEXT), (back, theme::MUTED)].iter().enumerate() {
        let y = y + 1 + i as u16;
        if y < r.bottom() {
            put(buf, x(s), y, r.width, s, fg(*c));
        }
    }
}

// ---------- teclas embaixo da moldura ----------
type Dica = (String, &'static str);
fn larg(d: &Dica) -> u16 {
    width(&d.0) + 3 + width(d.1)
}

/// As teclas principais, quebradas em até `max` linhas (as que não couberem saem do fim).
fn linhas_de_teclas(app: &App, w: u16, max: usize) -> Vec<Vec<Dica>> {
    let tty = app.report.tty;
    let k = |a: Action| if tty { app.keys.label_simple(a) } else { app.keys.label(a) };
    let mut itens: Vec<Dica> = vec![(k(Action::TocarPausar), n!("tocar/pausar")), (super::pair(&k(Action::Anterior), &k(Action::Proxima)), n!("música")), ("←→".into(), n!("tempo")), ("↑↓".into(), n!("volume"))];
    // na janela pequena não dá para voltar às telas
    if !app.mini_auto {
        itens.push((k(Action::MiniPlayer), n!("telas")));
    }
    itens.push((k(Action::Favoritar), "♥"));
    itens.push((k(Action::Paleta), n!("comandos")));
    let itens = itens.into_iter().map(|(k, d)| (k, crate::lingua::t(d)));
    let mut v: Vec<Vec<Dica>> = vec![vec![]];
    let mut usado = 0;
    for d in itens {
        let n = larg(&d);
        let cheia = !v[v.len() - 1].is_empty() && usado + 2 + n > w;
        if cheia && v.len() == max {
            break;
        }
        if cheia {
            v.push(vec![]);
            usado = 0;
        }
        usado += n + if usado > 0 { 2 } else { 0 };
        if let Some(l) = v.last_mut() {
            l.push(d);
        }
    }
    v
}

/// Teclinhas centralizadas, a partir da linha `y`.
fn teclas(app: &App, buf: &mut Buffer, r: Rect, y: u16, linhas: &[Vec<Dica>]) {
    for (i, l) in linhas.iter().enumerate() {
        let total = l.iter().map(|d| larg(d) + 2).sum::<u16>() - 2;
        let mut x = meio(r, total);
        for d in l {
            if x + larg(d) > r.right() {
                break;
            }
            x += keycap(buf, x, y + i as u16, &d.0, &app.palette) + 1;
            x += put(buf, x, y + i as u16, width(d.1), d.1, fg(theme::MUTED).remove_modifier(Modifier::BOLD)) + 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escolhe_em_pe_ou_deitado_pela_proporcao() {
        for (w, h, pe) in [
            (80, 60, true),
            (200, 50, false),
            (80, 24, false),
            (95, 50, true), // meia tela Full HD
            (45, 30, true),
            (100, 50, false), // quadrada: deitado
            (30, 5, false),
            (24, 13, false), // alta, mas baixa demais para empilhar
        ] {
            assert_eq!(em_pe(w, h, 2.0), pe, "{w}×{h}");
        }
    }
}
