// Modo compacto (Alt+M ou F10): capa pequena, música, visualizador de uma linha, tempo e controles.
// Entra sozinho abaixo de 100×30; abaixo de 60×20 é a única tela.
//
//  ╭─✦─ Sidera Música ─────────────────────────────╮
//  │ ▒▒▒▒▒▒  Título da música                      │
//  │ ▒capa▒  Artista ◆ Álbum                       │
//  │ ▒▒▒▒▒▒  ▂▃▅▇▅▃▂▁▂▃▅  (visualizador)          │
//  │ 0:42 ━━━━━━━●──────────────────────── 3:32    │
//  │ ⇄  ⏮  −10  ◖⏸◗  +10  ⏭  ↻        ▁▃▅▇ 65%     │
//  ╰───────────────────────────────────────────────╯
//   Espaço ⏯  Z B música  , . tempo  ↑ ↓ volume  Alt+M telas
use super::widgets::*;
use super::Covers;
use crate::app::{App, Btn, Hit};
use crate::config::{Repetir, Visual};
use crate::keys::Action;
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

/// Tamanho máximo: numa janela grande ele fica como uma caixinha no centro.
const MAX_W: u16 = 78;
const MAX_H: u16 = 10;

pub fn draw(app: &mut App, covers: &mut Covers, f: &mut Frame, full: Rect) {
    let p = app.palette;
    let (aw, ah) = (full.width.min(MAX_W), full.height.min(MAX_H));
    let area = Rect { x: full.x + (full.width - aw) / 2, y: full.y + (full.height - ah) / 2, width: aw, height: ah };
    // uma linha embaixo para as teclas, se couber
    let hint_row = area.height >= 8;
    let r = Rect {
        x: area.x + u16::from(area.width >= 50),
        y: area.y,
        width: area.width.saturating_sub(if area.width >= 50 { 2 } else { 0 }),
        height: area.height.saturating_sub(u16::from(hint_row)),
    };
    let inner = panel(f.buffer_mut(), r, &p, Some("Sidera Música"), true, true);
    if inner.width < 10 || inner.height == 0 {
        return;
    }
    if hint_row {
        hints(app, f, Rect { x: area.x + 1, y: area.bottom() - 1, width: area.width.saturating_sub(2), height: 1 });
    }

    // visualizador: atualiza aqui também (a tela Tocando agora não está sendo desenhada)
    let samples: Vec<f32> = app.player.shared.viz.lock().unwrap().iter().copied().collect();
    let rate = app.player.shared.rate.load(std::sync::atomic::Ordering::Relaxed) as f32;
    let playing = app.is_playing();

    let Some(t) = app.now.clone() else {
        app.viz.update(&samples, 24, rate, playing);
        let buf = f.buffer_mut();
        let y = inner.y + inner.height.saturating_sub(3) / 2;
        put_grad(buf, inner.x + 1, y, inner.width.saturating_sub(2), "Nada tocando", |s| p.grad3(s), true);
        let play = format!("{} toca a biblioteca toda", app.keys.label(Action::TocarPausar));
        let back = if app.mini_auto {
            "Para escolher, aumente a janela".to_string()
        } else {
            format!("Para escolher, {} volta às telas", app.keys.label(Action::MiniPlayer))
        };
        put(buf, inner.x + 1, y + 1, inner.width.saturating_sub(2), &play, fg(theme::TEXT));
        put(buf, inner.x + 1, y + 2, inner.width.saturating_sub(2), &back, fg(theme::MUTED));
        return;
    };

    // capa à esquerda (só se sobrar largura para o resto)
    let h = inner.height;
    let ratio = covers.font_ratio();
    let ch = h.min(10);
    let cw = (ch as f32 * ratio).round() as u16;
    let show_cover = h >= 3 && inner.width >= cw + 34;
    let (x0, cover_w) = if show_cover { (inner.x + cw + 2, cw) } else { (inner.x, 0) };
    if show_cover {
        let cr = Rect { x: inner.x, y: inner.y + (h - ch) / 2, width: cover_w, height: ch };
        covers.mini(f, cr, t.info.cover.as_deref(), &p);
    }
    let w = inner.right().saturating_sub(x0);
    let buf = f.buffer_mut();

    // linhas fixas de baixo: tempo e controles; em cima: título e artista
    let ctrl_y = inner.bottom() - 1;
    let time_y = if h >= 2 { Some(ctrl_y - 1) } else { None };
    put_grad(buf, x0, inner.y, w, &t.info.title, |s| p.grad3(0.1 + s * 0.8), true);
    let mut top = inner.y + 1;
    if h >= 4 {
        put(buf, x0, top, w, &format!("{} ◆ {}", t.info.artist, t.info.album), fg(theme::MUTED));
        top += 1;
    }

    // visualizador no espaço do meio
    let viz_h = time_y.unwrap_or(ctrl_y).saturating_sub(top);
    let vw = w.min(48);
    if viz_h >= 1 && vw >= 8 && app.cfg.visualizador_ligado {
        // uma linha só, logo acima da barra de tempo
        let vr = Rect { x: x0, y: top + viz_h - 1, width: vw, height: 1 };
        if app.cfg.visualizador == Visual::Barras {
            app.viz.update(&samples, (vw as usize).div_ceil(2), rate, playing);
            viz_bars(buf, vr, Rect::default(), &app.viz.bars, &p, true);
        } else {
            app.viz.update(&samples, (vw as usize).div_ceil(2), rate, playing);
            viz_wave(buf, vr, Rect::default(), &app.viz.wave, &p);
        }
    } else {
        app.viz.update(&samples, 24, rate, playing);
    }

    // tempo
    if let Some(ty) = time_y {
        let pos = app.player.shared.pos();
        let dur = app.duration();
        let a = util::fmt_dur(pos);
        let b = util::fmt_dur(dur);
        put(buf, x0, ty, width(&a), &a, fg(theme::TEXT));
        let bw = w.saturating_sub(width(&a) + width(&b) + 2);
        if bw >= 4 {
            let br = Rect { x: x0 + width(&a) + 1, y: ty, width: bw, height: 1 };
            progress(buf, br, if dur > 0.0 { pos / dur } else { 0.0 }, &p, true);
            app.hits.push((br, Hit::Seek));
        }
        put(buf, inner.right().saturating_sub(width(&b)), ty, width(&b), &b, fg(theme::MUTED));
    }

    // controles + volume
    let items: [(&str, Btn, bool); 7] = [
        ("⇄", Btn::Shuffle, app.cfg.aleatorio),
        ("⏮", Btn::Prev, false),
        ("−10", Btn::Back10, false),
        (if playing { "⏸" } else { "▶" }, Btn::PlayPause, true),
        ("+10", Btn::Fwd10, false),
        ("⏭", Btn::Next, false),
        (if app.cfg.repetir == Repetir::Uma { "↻¹" } else { "↻" }, Btn::Repeat, app.cfg.repetir != Repetir::Nao),
    ];
    let vol_w = 8 + 5;
    let gap: u16 = if w >= 44 + vol_w { 3 } else { 2 };
    let mut x = x0;
    for (s, b, on) in items {
        if x + width(s) + 4 > inner.right() {
            break;
        }
        let start = x;
        if b == Btn::PlayPause {
            x += pill(buf, x, ctrl_y, &format!(" {s} "), &p, 6);
        } else {
            let c = if on { p.accent.mix(theme::WHITE, 0.25) } else if matches!(b, Btn::Shuffle | Btn::Repeat) { theme::DIM } else { theme::TEXT };
            x += put(buf, x, ctrl_y, width(s), s, fg(c).add_modifier(Modifier::BOLD));
        }
        app.hits.push((Rect { x: start.saturating_sub(1), y: ctrl_y, width: x - start + 2, height: 1 }, Hit::Btn(b)));
        x += gap;
    }
    if inner.right() >= x + vol_w {
        let vx = inner.right() - vol_w;
        volume(buf, vx, ctrl_y, app.cfg.volume, &p);
        app.hits.push((Rect { x: vx, y: ctrl_y, width: 8, height: 1 }, Hit::Volume));
        let vol = if app.mudo { "mudo".to_string() } else { format!("{}%", (app.cfg.volume * 100.0).round()) };
        put(buf, vx + 9, ctrl_y, 4, &vol, fg(if app.mudo { theme::PINK } else { theme::TEXT }));
    }
}

/// Linha de teclas do mini player (só as que valem aqui).
fn hints(app: &App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let tty = app.report.tty;
    let k = |a: Action| if tty { app.keys.label_simple(a) } else { app.keys.label(a) };
    let mut items: Vec<(String, &str)> = vec![
        (k(Action::TocarPausar), "tocar/pausar"),
        (super::pair(&k(Action::Anterior), &k(Action::Proxima)), "música"),
        ("←→".into(), "tempo"),
        ("↑↓".into(), "volume"),
    ];
    // na janela pequena não dá para voltar às telas
    if !app.mini_auto {
        items.push((k(Action::MiniPlayer), "telas"));
    }
    let buf = f.buffer_mut();
    let mut x = r.x;
    for (key, label) in items {
        let need = width(&key) + width(label) + 4;
        if x + need > r.right() {
            break;
        }
        x += keycap(buf, x, r.y, &key, &p) + 1;
        x += put(buf, x, r.y, width(label), label, fg(theme::MUTED)) + 2;
    }
}
