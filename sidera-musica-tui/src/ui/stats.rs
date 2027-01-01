// F7 Estatísticas.
use super::widgets::*;
use crate::app::App;
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

pub fn draw(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let b = Rect { x: r.x + 1, y: r.y, width: r.width.saturating_sub(2), height: r.height };
    let st = &app.stats;
    // cartões
    let cards = [
        (t!("TEMPO OUVIDO"), util::fmt_long(st.total_secs())),
        (t!("VEZES TOCADAS"), util::fmt_int(st.total_plays() as usize)),
        (t!("MÚSICAS DIFERENTES"), util::fmt_int(st.distinct())),
    ];
    let cw = b.width / 3;
    for (i, (t, v)) in cards.iter().enumerate() {
        let cr = Rect { x: b.x + cw * i as u16, y: b.y, width: cw - 1, height: 4 };
        let inner = panel(f.buffer_mut(), cr, &p, None, i == 0, true);
        let buf = f.buffer_mut();
        put(buf, inner.x, inner.y, inner.width, &spaced(t), fg(theme::MUTED));
        put_grad(buf, inner.x, inner.y + 1, inner.width, v, |s| p.grad3(0.1 + s * 0.8), true);
    }
    // gráfico dos últimos 14 dias
    let gh = (b.height.saturating_sub(5) / 2).clamp(7, 14);
    let gr = Rect { x: b.x, y: b.y + 5, width: b.width, height: gh };
    let inner = panel(f.buffer_mut(), gr, &p, Some(t!("Últimos 14 dias")), true, true);
    let buf = f.buffer_mut();
    let days = st.last_days(util::now_secs());
    let max = days.iter().map(|d| d.1).fold(0.0, f64::max).max(60.0);
    let col_w = (inner.width / 14).max(3);
    let bar_w = (col_w - 1).clamp(1, 4);
    let ch = inner.height.saturating_sub(2);
    const E: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    for (i, (label, secs)) in days.iter().enumerate() {
        let x = inner.x + col_w * i as u16;
        let v = (secs / max) as f32 * ch as f32 * 8.0;
        for row in 0..ch {
            let y = inner.y + ch - 1 - row;
            let filled = v - row as f32 * 8.0;
            if filled <= 0.0 {
                if row == 0 {
                    for k in 0..bar_w {
                        buf[(x + k, y)].set_symbol("▁").set_fg(theme::DIM.mix(theme::BG, 0.5).c());
                    }
                }
                continue;
            }
            let k = filled.min(8.0).round() as usize;
            let t = row as f32 / ch.max(1) as f32;
            for kx in 0..bar_w {
                buf[(x + kx, y)].set_symbol(E[k]).set_fg(p.accent2.mix(p.accent, t).mix(theme::WHITE, t * 0.4).c());
            }
        }
        let lab = if i == 13 { t!("hoje").to_string() } else { label.clone() };
        let lab = if col_w < 5 { lab.chars().take(2).collect() } else { lab };
        put(buf, x, inner.y + ch, col_w, &lab, fg(if i == 13 { theme::PALE } else { theme::DIM }));
        if *secs > 0.0 && col_w >= 5 {
            let m = format!("{}m", (secs / 60.0).round());
            let top = inner.y + ch - 1 - ((v / 8.0).ceil() as u16).min(ch - 1);
            if top > inner.y {
                put(buf, x, top - 1, col_w, &m, fg(theme::MUTED));
            }
        }
    }
    // tops
    let ty = gr.bottom() + 1;
    let th = b.bottom().saturating_sub(ty);
    if th < 4 {
        return;
    }
    let half = b.width / 2;
    let tops = [(t!("Músicas mais tocadas"), true), (t!("Artistas mais ouvidos"), false)];
    for (k, (title, songs)) in tops.iter().enumerate() {
        let rr = Rect { x: b.x + half * k as u16, y: ty, width: half - 1, height: th };
        let inner = panel(f.buffer_mut(), rr, &p, Some(title), false, true);
        let buf = f.buffer_mut();
        let list: Vec<(String, String, u32)> = if *songs {
            st.top_tracks(inner.height as usize)
                .into_iter()
                .map(|(key, n)| {
                    let t = st.titles.get(&key).cloned().unwrap_or_else(|| key.split('|').nth(1).unwrap_or("").to_string());
                    let a = st.artists.get(&key).cloned().unwrap_or_default();
                    (t, a, n)
                })
                .collect()
        } else {
            st.top_artists(inner.height as usize).into_iter().map(|(a, n)| (a, String::new(), n)).collect()
        };
        if list.is_empty() {
            put(buf, inner.x, inner.y, inner.width, t!("Ainda sem dados."), fg(theme::DIM));
            put(buf, inner.x, inner.y + 1, inner.width, t!("Uma música conta depois de 30 s"), fg(theme::DIM));
            put(buf, inner.x, inner.y + 2, inner.width, t!("ou da metade dela."), fg(theme::DIM));
        }
        let maxn = list.first().map(|x| x.2).unwrap_or(1).max(1);
        for (i, (a, b2, n)) in list.iter().enumerate() {
            let y = inner.y + i as u16;
            if y >= inner.bottom() {
                break;
            }
            put(buf, inner.x, y, 3, &format!("{:>2}", i + 1), fg(theme::DIM));
            let cnt = format!("{n}×");
            let bw = ((*n as f32 / maxn as f32) * 8.0).round() as u16;
            let w = inner.width.saturating_sub(width(&cnt) + 14);
            let tw = put(buf, inner.x + 3, y, w, a, fg(theme::TEXT).add_modifier(if i == 0 { Modifier::BOLD } else { Modifier::empty() }));
            if !b2.is_empty() && w > tw + 3 {
                put(buf, inner.x + 3 + tw + 2, y, w - tw - 2, b2, fg(theme::MUTED));
            }
            let bx = inner.right() - width(&cnt) - 10;
            for j in 0..bw {
                buf[(bx + j, y)].set_symbol("▬").set_fg(p.grad2(j as f32 / 8.0).c());
            }
            put(buf, inner.right() - width(&cnt), y, width(&cnt), &cnt, fg(theme::PALE));
        }
    }
}
