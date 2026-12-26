// F4 Tocando agora: capa grande com brilho e o visualizador colado embaixo; à direita título,
// etiquetas, controles e "A seguir".
use super::widgets::*;
use super::{Covers, compact, square};
use crate::app::{App, Btn, Hit};
use crate::config::{Repetir, Visual};
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

pub fn draw(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let small = compact(r);
    // esquerda: capa + visualizador
    let left_w = if small { 0 } else { (r.width * 42 / 100).max(30) };
    if left_w > 0 {
        let lr = Rect { x: r.x + 1, y: r.y, width: left_w, height: r.height };
        let inner = panel(f.buffer_mut(), lr, &p, None, true, true);
        let viz_h = (inner.height / 4).clamp(4, 9);
        let refl_h = (viz_h / 2).max(2);
        let cover_area = Rect { x: inner.x + 2, y: inner.y + 1, width: inner.width.saturating_sub(4), height: inner.height.saturating_sub(viz_h + refl_h + 1) };
        let cr = square(cover_area, covers.font_ratio());
        glow(f.buffer_mut(), cr, inner, &p, 2);
        let cover = app.now.as_ref().and_then(|t| t.info.cover.clone());
        covers.draw(f, cr, cover.as_deref(), &p);
        // visualizador colado na base da capa
        let vw = cr.width + 4;
        let vx = cr.x.saturating_sub(2);
        let vr = Rect { x: vx, y: cr.bottom(), width: vw.min(inner.right() - vx), height: viz_h };
        let rr = Rect { x: vr.x, y: vr.bottom(), width: vr.width, height: refl_h.min(inner.bottom().saturating_sub(vr.bottom())) };
        let n = vr.width as usize;
        let rate = app.player.shared.rate.load(std::sync::atomic::Ordering::Relaxed) as f32;
        let samples: Vec<f32> = app.player.shared.viz.lock().unwrap().iter().copied().collect();
        let playing = app.is_playing();
        app.viz.update(&samples, n.div_ceil(2), rate, playing);
        // linha da base: brilho fino
        let buf = f.buffer_mut();
        if !app.cfg.visualizador_ligado {
            // desligado: só a capa
        } else if app.cfg.visualizador == Visual::Barras {
            viz_bars(buf, vr, rr, &app.viz.bars, &p, true);
        } else {
            viz_wave(buf, vr, rr, &app.viz.wave, &p);
        }
    } else {
        let samples: Vec<f32> = app.player.shared.viz.lock().unwrap().iter().copied().collect();
        let rate = app.player.shared.rate.load(std::sync::atomic::Ordering::Relaxed) as f32;
        let playing = app.is_playing();
        app.viz.update(&samples, 24, rate, playing);
    }

    // direita
    let rx = r.x + left_w + 2;
    let rw = r.right().saturating_sub(rx + 1);
    let buf = f.buffer_mut();
    let mut y = r.y + 1;
    put(buf, rx + 1, y, rw, &format!("{}  ✧", spaced("TOCANDO AGORA")), fg(theme::MUTED));
    y += 2;
    let Some(t) = app.now.clone() else {
        put_grad(buf, rx + 1, y, rw, "Nada tocando ainda", |s| p.grad3(s), true);
        put(buf, rx + 1, y + 2, rw, "Escolha uma música na Biblioteca (F3) e aperte Enter.", fg(theme::MUTED));
        return;
    };
    put_grad(buf, rx + 1, y, rw.saturating_sub(2), &t.info.title, |s| p.grad3(s * 0.95), true);
    y += 1;
    let mut meta = vec![t.info.artist.clone(), t.info.album.clone()];
    if let Some(yr) = t.info.year {
        meta.push(yr.to_string());
    }
    let mut x = rx + 1;
    for (i, m) in meta.iter().enumerate() {
        if i > 0 {
            x += put(buf, x, y + 1, 3, " ◆ ", fg(p.accent2));
        }
        x += put(buf, x, y + 1, rx + rw - x.min(rx + rw), m, fg(theme::TEXT));
    }
    y += 3;
    // etiquetas
    let mut x = rx + 1;
    let lim = rx + rw;
    let mut chips: Vec<(String, theme::Rgb)> = vec![(t.info.format.clone(), p.accent.mix(theme::WHITE, 0.3))];
    if let Some(sr) = t.info.sample_rate {
        let khz = util::fmt_khz(sr);
        chips.push((match t.info.bit_depth {
            Some(b) => format!("{khz} kHz · {b} bits"),
            None => format!("{khz} kHz"),
        }, theme::PALE));
    }
    if t.info.track_no > 0 {
        let tot = if t.info.track_total > 0 {
            t.info.track_total as usize
        } else {
            app.tracks.iter().filter(|x| x.album_key() == t.album_key()).count()
        };
        chips.push((format!("faixa {}/{}", t.info.track_no, tot.max(t.info.track_no as usize)), theme::PALE));
    }
    let fav = app.favorites.contains(&t.key());
    for (s, c) in chips {
        x += chip(buf, x, y, &s, c, lim.saturating_sub(x)) + 1;
    }
    let favs = if fav { "♥ favorita" } else { "♡ favoritar" };
    let fx = x;
    x += chip(buf, x, y, favs, if fav { theme::PINK } else { theme::MUTED }, lim.saturating_sub(x));
    app.hits.push((Rect { x: fx, y, width: x - fx, height: 1 }, Hit::Btn(Btn::Fav)));
    y += 2;

    // painel do meio: tempo, controles, volume
    let ph = 7.min(r.bottom().saturating_sub(y));
    let pr = Rect { x: rx, y, width: rw, height: ph };
    let inner = panel(f.buffer_mut(), pr, &p, None, false, true);
    let buf = f.buffer_mut();
    if inner.height >= 1 {
        let pos = app.player.shared.pos();
        let dur = app.duration();
        let a = util::fmt_dur(pos);
        let b = util::fmt_dur(dur);
        put(buf, inner.x, inner.y, width(&a), &a, fg(theme::TEXT));
        let br = Rect { x: inner.x + width(&a) + 1, y: inner.y, width: inner.width.saturating_sub(width(&a) + width(&b) + 2), height: 1 };
        progress(buf, br, if dur > 0.0 { pos / dur } else { 0.0 }, &p, true);
        app.hits.push((br, Hit::Seek));
        put(buf, inner.right() - width(&b), inner.y, width(&b), &b, fg(theme::MUTED));
    }
    if inner.height >= 3 {
        // controles centralizados
        let playing = app.is_playing();
        let items: [(&str, Btn, bool); 7] = [
            ("⇄", Btn::Shuffle, app.cfg.aleatorio),
            ("⏮", Btn::Prev, false),
            ("−10", Btn::Back10, false),
            (if playing { "⏸" } else { "▶" }, Btn::PlayPause, true),
            ("+10", Btn::Fwd10, false),
            ("⏭", Btn::Next, false),
            (if app.cfg.repetir == Repetir::Uma { "↻¹" } else { "↻" }, Btn::Repeat, app.cfg.repetir != Repetir::Nao),
        ];
        let total: u16 = items.iter().map(|(s, b, _)| width(s) + if *b == Btn::PlayPause { 4 } else { 0 }).sum::<u16>() + 4 * 6;
        let mut x = inner.x + inner.width.saturating_sub(total) / 2;
        let cy = inner.y + 2;
        for (s, b, on) in items {
            let start = x;
            if b == Btn::PlayPause {
                x += pill(buf, x, cy, &format!(" {s} "), &p, 6);
            } else {
                let c = if on { p.accent.mix(theme::WHITE, 0.25) } else if matches!(b, Btn::Shuffle | Btn::Repeat) { theme::DIM } else { theme::TEXT };
                x += put(buf, x, cy, width(s), s, fg(c).add_modifier(Modifier::BOLD));
            }
            app.hits.push((Rect { x: start.saturating_sub(1), y: cy, width: x - start + 2, height: 1 }, Hit::Btn(b)));
            x += 4;
        }
    }
    if inner.height >= 5 {
        let y2 = inner.y + 4;
        let mut x = inner.x;
        x += put(buf, x, y2, 7, "volume ", fg(theme::MUTED));
        let vx = x;
        x += volume(buf, x, y2, app.cfg.volume, &p);
        app.hits.push((Rect { x: vx, y: y2, width: 8, height: 1 }, Hit::Volume));
        let vol = if app.mudo { "mudo".to_string() } else { format!("{}%", (app.cfg.volume * 100.0).round()) };
        x += put(buf, x + 1, y2, 5, &vol, fg(if app.mudo { theme::PINK } else { theme::TEXT })) + 4;
        let eq = if app.cfg.eq.ligado { format!("eq {}", app.cfg.eq.predefinicao) } else { "eq desligado".into() };
        x += put(buf, x, y2, inner.right().saturating_sub(x), &eq, fg(if app.cfg.eq.ligado { p.accent2.mix(theme::WHITE, 0.3) } else { theme::DIM })) + 4;
        let sp = format!("velocidade {}×", util::fmt_speed(app.cfg.velocidade));
        put(buf, x, y2, inner.right().saturating_sub(x), &sp, fg(theme::MUTED));
    }
    y = pr.bottom() + 1;

    // letra no lugar de "A seguir"
    if app.cfg.letra {
        if y + 2 < r.bottom() {
            super::lyrics::draw(app, f, Rect { x: rx + 1, y, width: rw.saturating_sub(1), height: r.bottom() - y });
        }
        return;
    }
    // A seguir
    if y + 2 < r.bottom() {
        put(buf, rx + 1, y, rw, &format!("{}  ✧", spaced("A SEGUIR")), fg(theme::MUTED));
        y += 2;
        let start = app.queue.pos.map(|p| p + 1).unwrap_or(0);
        let ups: Vec<u64> = app.queue.items.iter().skip(start).take(5).copied().collect();
        if ups.is_empty() {
            put(buf, rx + 1, y, rw, "Nada na fila depois desta.", fg(theme::DIM));
        }
        let ratio = covers.font_ratio();
        for (i, id) in ups.iter().enumerate() {
            let row_h = if r.bottom().saturating_sub(y) >= (ups.len() as u16 - i as u16) * 2 { 2 } else { 1 };
            if y + row_h > r.bottom() {
                break;
            }
            let Some(&ti) = app.by_id.get(id) else { continue };
            let t = app.tracks[ti].clone();
            let buf = f.buffer_mut();
            put(buf, rx + 1, y, 2, &circled(start - app.queue.pos.map(|p| p).unwrap_or(0) + i + 1), fg(p.accent.mix(theme::WHITE, 0.2)));
            let tw = (row_h as f32 * ratio).round() as u16;
            let tr = Rect { x: rx + 4, y, width: tw, height: row_h };
            covers.mini(f, tr, t.info.cover.as_deref(), &p);
            let buf = f.buffer_mut();
            let x = tr.right() + 2;
            let dur = util::fmt_dur(t.info.duration);
            let w = (rx + rw).saturating_sub(x + width(&dur) + 1);
            put(buf, x, y, w, &t.info.title, fg(theme::TEXT).add_modifier(Modifier::BOLD));
            if row_h > 1 {
                put(buf, x, y + 1, w, &t.info.artist, fg(theme::MUTED));
            } else {
                let tw2 = width(&fit(&t.info.title, w as usize)) + 2;
                put(buf, x + tw2, y, w.saturating_sub(tw2), &t.info.artist, fg(theme::MUTED));
            }
            put(buf, (rx + rw).saturating_sub(width(&dur)), y, width(&dur), &dur, fg(theme::MUTED));
            app.hits.push((Rect { x: rx, y, width: rw, height: row_h }, Hit::UpNext(i)));
            y += row_h;
            if row_h > 1 {
                y += 0;
            }
        }
    }
    let _ = Style::default();
}
