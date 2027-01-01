// F8 Equalizador: pré-amplificação + 10 bandas em barras verticais.
use super::widgets::*;
use crate::app::{App, Btn, Hit};
use crate::audio::dsp::EQ_LABELS;
use crate::theme;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

pub fn draw(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let b = Rect { x: r.x + 1, y: r.y, width: r.width.saturating_sub(2), height: r.height };
    let inner = panel(f.buffer_mut(), b, &p, Some(t!("Equalizador de 10 bandas")), true, true);
    let buf = f.buffer_mut();
    let e = app.cfg.eq.clone();
    // linha de cima: ligado, predefinição, salvar
    let mut x = inner.x;
    let y = inner.y;
    let on = if e.ligado { t!(" ● ligado ") } else { t!(" ○ desligado ") };
    let w = if e.ligado { pill(buf, x, y, on, &p, 20) } else { chip(buf, x, y, on, theme::MUTED, 20) };
    app.hits.push((Rect { x, y, width: w, height: 1 }, Hit::Btn(Btn::EqToggle)));
    x += w + 3;
    x += put(buf, x, y, 24, t!("predefinição "), fg(theme::MUTED));
    let lx = x;
    x += put(buf, x, y, 2, "‹ ", fg(p.accent));
    app.hits.push((Rect { x: lx, y, width: 2, height: 1 }, Hit::Btn(Btn::EqPrevPreset)));
    x += put_grad(buf, x, y, 24, crate::lingua::t(&e.predefinicao), |t| p.grad3(0.1 + t * 0.7), true);
    let rx = x;
    x += put(buf, x, y, 2, " ›", fg(p.accent));
    app.hits.push((Rect { x: rx, y, width: 2, height: 1 }, Hit::Btn(Btn::EqNextPreset)));
    x += 3;
    let sx = x;
    let sw = chip(buf, x, y, t!("salvar como…"), theme::PALE, inner.right().saturating_sub(x));
    app.hits.push((Rect { x: sx, y, width: sw, height: 1 }, Hit::Btn(Btn::EqSave)));
    // barras
    let top = inner.y + 3;
    let h = inner.height.saturating_sub(6).max(5);
    let h = if h % 2 == 0 { h - 1 } else { h };
    let mid = top + h / 2;
    let n = 11u16;
    let col = (inner.width / n).max(4);
    let bw = (col - 2).clamp(2, 6);
    let start_x = inner.x + (inner.width.saturating_sub(col * n)) / 2;
    for band in 0..11usize {
        let v = if band == 0 { e.pre } else { e.ganhos[band - 1] };
        let x0 = start_x + col * band as u16 + (col - bw) / 2;
        let sel = band == app.eq_sel;
        let half = (h / 2) as f32;
        // trilho
        for yy in top..top + h {
            for k in 0..bw {
                let c = &mut buf[(x0 + k, yy)];
                c.set_symbol(if yy == mid { "─" } else { "·" }).set_fg(theme::DIM.mix(theme::BG, if yy == mid { 0.1 } else { 0.55 }).c());
            }
        }
        let dim = if e.ligado { 0.0 } else { 0.55 };
        // bolinha do valor e a barra do zero até ela
        let vy = (mid as f32 - (v / 12.0) * half).round() as u16;
        let vy = vy.clamp(top, top + h - 1);
        let (from, to) = if vy < mid { (vy + 1, mid) } else { (mid + 1, vy) };
        for yy in from..to {
            let t = (yy as f32 - mid as f32).abs() / half;
            let c = if vy < mid { p.accent.mix(theme::WHITE, t * 0.45) } else { p.accent2.mix(theme::BG, t * 0.3) };
            for kx in 0..bw {
                buf[(x0 + kx, yy)].set_symbol("█").set_fg(c.mix(theme::BG, dim).c());
            }
        }
        for kx in 0..bw {
            buf[(x0 + kx, vy)].set_symbol(if kx == bw / 2 { "◉" } else { "━" }).set_fg(if sel { theme::WHITE } else { theme::PALE.mix(theme::BG, dim) }.c());
        }
        let val = format!("{}{}", if v > 0.0 { "+" } else { "" }, v);
        put(buf, x0 + bw.saturating_sub(width(&val)) / 2, top - 1, col, &val, fg(if sel { theme::WHITE } else { theme::MUTED }));
        let lab = if band == 0 { t!("pré") } else { EQ_LABELS[band - 1] };
        let ly = top + h;
        put(buf, x0 + bw.saturating_sub(width(lab)) / 2, ly, col, lab, if sel { fg(p.accent).add_modifier(Modifier::BOLD) } else { fg(theme::MUTED) });
        if sel {
            put(buf, x0 + bw.saturating_sub(1) / 2, ly + 1, 1, "▔", fg(p.accent));
        }
        app.hits.push((Rect { x: x0, y: top, width: bw, height: h }, Hit::EqBand(band)));
    }
    let foot = t!("←→ escolhe a banda · ↑↓ ajusta 1 dB, com Shift 3 dB (−12 a +12) · clique ou arraste nas barras");
    put(buf, inner.x, inner.bottom() - 1, inner.width, foot, fg(theme::DIM));
}
