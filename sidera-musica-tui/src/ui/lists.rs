// F2 Fila, F5 Busca e F6 Playlists.
use super::widgets::*;
use super::{Covers, mini_player, scroll_to, sel_bar, track_row, track_row_as, zebra};
use crate::app::{AUTO_PLAYLISTS, App, Focus, Hit, SearchRow};
use crate::keys::Action;
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

fn body_and_mini(r: Rect) -> (Rect, Rect) {
    let mh = if r.height >= 24 { 4 } else { 3 };
    (Rect { x: r.x + 1, y: r.y, width: r.width.saturating_sub(2), height: r.height.saturating_sub(mh) }, Rect { x: r.x + 1, y: r.bottom() - mh, width: r.width.saturating_sub(2), height: mh })
}

pub fn queue(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let (b, m) = body_and_mini(r);
    let total: f64 = app.queue.items.iter().filter_map(|id| app.track(*id)).map(|t| t.info.duration).sum();
    let title = tf!("Fila · {} · {}", util::plural(app.queue.items.len(), t!("música"), t!("músicas")), util::fmt_long(total));
    let inner = panel(f.buffer_mut(), b, &p, Some(&title), true, true);
    let buf = f.buffer_mut();
    if app.queue.items.is_empty() {
        put(buf, inner.x, inner.y, inner.width, &tf!("A fila está vazia. Na Biblioteca, Enter toca e {} põe na fila.", app.keys.label(Action::PorNaFila)), fg(theme::MUTED));
    }
    let h = inner.height as usize;
    let vis = app.queue_visible();
    if vis.is_empty() && !app.queue.items.is_empty() {
        put(buf, inner.x, inner.y, inner.width, &tf!("Nenhuma favorita na fila · {} mostra todas", app.keys.label(Action::SoFavoritas)), fg(theme::MUTED));
    }
    scroll_to(vis.iter().position(|i| *i == app.q_sel).unwrap_or(0), &mut app.q_scroll, h);
    let cur = app.queue.pos;
    for (vi, &i) in vis.iter().skip(app.q_scroll).take(h).enumerate() {
        let y = inner.y + vi as u16;
        let line = Rect { x: inner.x, y, width: inner.width, height: 1 };
        zebra(buf, line, i);
        if i == app.q_sel {
            sel_bar(buf, line, &p, true);
        }
        let id = app.queue.items[i];
        match app.by_id.get(&id) {
            Some(&ti) => {
                let done = cur.map(|c| i < c).unwrap_or(false);
                track_row_as(app, buf, line, ti, Some(i + 1), true, cur == Some(i) && app.now.is_some());
                if done {
                    // já tocadas: mais apagadas
                    for x in line.left()..line.right() {
                        let c = &mut buf[(x, y)];
                        if let ratatui::style::Color::Rgb(r, g, b) = c.fg {
                            c.set_fg(theme::Rgb(r, g, b).mix(theme::BG, 0.45).c());
                        }
                    }
                }
            }
            None => {
                put(buf, line.x + 4, y, line.width - 4, t!("(não está mais na biblioteca)"), fg(theme::DIM));
            }
        }
        app.hits.push((line, Hit::QueueRow(i)));
    }
    mini_player(app, covers, f, m);
}

pub fn search(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let (b, m) = body_and_mini(r);
    let inner = panel(f.buffer_mut(), b, &p, Some(t!("Busca em toda a biblioteca")), true, true);
    let buf = f.buffer_mut();
    // campo
    let field = Rect { x: inner.x, y: inner.y, width: inner.width, height: 1 };
    for x in field.left()..field.right() {
        buf[(x, field.y)].set_bg(theme::KEYBG.c());
    }
    let shown = if app.search.is_empty() && !app.search_edit { t!("digite para buscar (artista, álbum, música)…").to_string() } else { app.search.clone() };
    let fx = put(buf, field.x + 1, field.y, 2, "⌕ ", fg(p.accent));
    let w = put(buf, field.x + 1 + fx, field.y, field.width.saturating_sub(4), &shown, fg(if app.search.is_empty() && !app.search_edit { theme::DIM } else { theme::WHITE }));
    if app.search_edit {
        let cx = field.x + 1 + fx + w;
        if cx < field.right() {
            buf[(cx, field.y)].set_symbol("▏").set_fg(p.accent.mix(theme::WHITE, 0.4).c());
        }
    }
    let lr = Rect { x: inner.x, y: inner.y + 2, width: inner.width, height: inner.height.saturating_sub(2) };
    if app.search_rows.is_empty() {
        if !app.search.is_empty() {
            put(buf, lr.x, lr.y, lr.width, t!("Nada encontrado."), fg(theme::MUTED));
        }
    }
    let h = lr.height as usize;
    scroll_to(app.search_sel, &mut app.search_scroll, h);
    for (vi, i) in (app.search_scroll..app.search_rows.len()).take(h).enumerate() {
        let y = lr.y + vi as u16;
        let line = Rect { x: lr.x, y, width: lr.width, height: 1 };
        let row = app.search_rows[i].clone();
        if i == app.search_sel && !app.search_edit && !matches!(row, SearchRow::Header(_)) {
            sel_bar(buf, line, &p, true);
        }
        match row {
            SearchRow::Header(s) => {
                put_grad(buf, line.x, y, line.width, &s, |t| p.grad3(0.2 + t * 0.6), true);
            }
            SearchRow::Song(ti) => track_row(app, buf, Rect { x: line.x + 2, width: line.width - 2, ..line }, ti, None, true),
            SearchRow::Album(_, a, ar) => {
                let w = put(buf, line.x + 2, y, line.width / 2, &a, fg(theme::TEXT).add_modifier(Modifier::BOLD));
                put(buf, line.x + 4 + w, y, line.width.saturating_sub(w + 4), crate::lingua::artista(&ar), fg(theme::MUTED));
            }
            SearchRow::Artist(_, a, n) => {
                let c = util::plural(n, t!("música"), t!("músicas"));
                put(buf, line.x + 2, y, line.width.saturating_sub(width(&c) + 4), crate::lingua::artista(&a), fg(theme::TEXT).add_modifier(Modifier::BOLD));
                put(buf, line.right() - width(&c), y, width(&c), &c, fg(theme::DIM));
            }
        }
        app.hits.push((line, Hit::SearchRow(i)));
    }
    mini_player(app, covers, f, m);
}

pub fn playlists(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let (b, m) = body_and_mini(r);
    let lw = (b.width * 32 / 100).clamp(26, 44);
    let lr = Rect { width: lw, ..b };
    let inner = panel(f.buffer_mut(), lr, &p, Some(t!("Playlists")), true, app.pl_focus == Focus::Left);
    let n = app.pl_count();
    let buf = f.buffer_mut();
    let mut rows: Vec<(usize, Option<&str>)> = vec![];
    for i in 0..n {
        if i == 0 {
            rows.push((usize::MAX, Some(t!("AUTOMÁTICAS"))));
        }
        if i == AUTO_PLAYLISTS.len() {
            rows.push((usize::MAX, Some(t!("SUAS PLAYLISTS"))));
        }
        rows.push((i, None));
    }
    if app.store.playlists.is_empty() {
        rows.push((usize::MAX, Some(t!("SUAS PLAYLISTS"))));
        rows.push((usize::MAX - 1, None));
    }
    let h = inner.height as usize;
    let sel_row = rows.iter().position(|x| x.0 == app.pl_sel).unwrap_or(0);
    scroll_to(sel_row, &mut app.pl_scroll, h);
    for (vi, (i, head)) in rows.iter().skip(app.pl_scroll).take(h).enumerate() {
        let y = inner.y + vi as u16;
        let line = Rect { x: inner.x, y, width: inner.width, height: 1 };
        if let Some(hd) = head {
            put(buf, line.x, y, line.width, &spaced(hd), fg(theme::DIM));
            continue;
        }
        if *i == usize::MAX - 1 {
            put(buf, line.x, y, line.width, &tf!("{} cria · {} importa M3U", app.keys.label(Action::NovaPlaylist), app.keys.label(Action::ImportarPlaylist)), fg(theme::DIM));
            continue;
        }
        if *i == app.pl_sel {
            sel_bar(buf, line, &p, app.pl_focus == Focus::Left);
        }
        let icon = if *i < AUTO_PLAYLISTS.len() { ["♥", "★", "↻", "✧", "✦"][*i] } else { "♫" };
        put(buf, line.x, y, 2, icon, fg(if *i == 0 { theme::PINK } else { p.accent }));
        let name = app.pl_name(*i);
        let cnt = if *i >= AUTO_PLAYLISTS.len() { app.store.playlists[*i - AUTO_PLAYLISTS.len()].items.len().to_string() } else { String::new() };
        put(buf, line.x + 2, y, line.width.saturating_sub(width(&cnt) + 3), &name, fg(if *i == app.pl_sel { theme::WHITE } else { theme::TEXT }));
        put(buf, line.right() - width(&cnt), y, width(&cnt), &cnt, fg(theme::DIM));
        app.hits.push((line, Hit::PlRow(*i)));
    }
    // direita: músicas
    let rr = Rect { x: lr.right() + 1, y: b.y, width: b.right().saturating_sub(lr.right() + 1), height: b.height };
    let name = app.pl_name(app.pl_sel);
    let items = app.pl_tracks(app.pl_sel);
    let total: f64 = items.iter().filter_map(|x| x.0).map(|i| app.tracks[i].info.duration).sum();
    let inner = panel(f.buffer_mut(), rr, &p, None, false, app.pl_focus == Focus::Right);
    let buf = f.buffer_mut();
    put(buf, inner.x, inner.y, inner.width, &format!("{}  ✧", spaced(t!("PLAYLIST"))), fg(theme::MUTED));
    put_grad(buf, inner.x, inner.y + 1, inner.width, &name, |t| p.grad3(t), true);
    let desc = if app.pl_sel < AUTO_PLAYLISTS.len() { crate::lingua::t(AUTO_PLAYLISTS[app.pl_sel].1).to_string() } else { t!("Sua playlist").into() };
    let missing = items.iter().filter(|x| x.0.is_none()).count();
    let mut info = format!("{desc} · {} · {}", util::plural(items.len(), t!("música"), t!("músicas")), util::fmt_long(total));
    if missing > 0 {
        info.push_str(&tf!(" · {} fora da biblioteca", missing));
    }
    put(buf, inner.x, inner.y + 2, inner.width, &info, fg(theme::MUTED));
    let lr2 = Rect { x: inner.x, y: inner.y + 4, width: inner.width, height: inner.height.saturating_sub(4) };
    if items.is_empty() {
        let msg = match app.pl_sel {
            0 => tf!("Nenhuma favorita ainda: aperte {} numa música.", app.keys.label(Action::Favoritar)),
            1 | 2 => t!("Ouça algumas músicas e elas aparecem aqui.").into(),
            _ => tf!("Vazia. Na Biblioteca, {} adiciona músicas a uma playlist.", app.keys.label(Action::AdicionarPlaylist)),
        };
        put(buf, lr2.x, lr2.y, lr2.width, &msg, fg(theme::DIM));
    }
    let h = lr2.height as usize;
    let vis = app.pl_visible(&items);
    if vis.is_empty() && !items.is_empty() {
        put(buf, lr2.x, lr2.y, lr2.width, &tf!("Nenhuma favorita aqui · {} mostra todas", app.keys.label(Action::SoFavoritas)), fg(theme::DIM));
    }
    scroll_to(vis.iter().position(|i| *i == app.pl_item_sel).unwrap_or(0), &mut app.pl_item_scroll, h);
    for (vi, &i) in vis.iter().skip(app.pl_item_scroll).take(h).enumerate() {
        let y = lr2.y + vi as u16;
        let line = Rect { x: lr2.x, y, width: lr2.width, height: 1 };
        zebra(buf, line, i);
        if i == app.pl_item_sel && app.pl_focus == Focus::Right {
            sel_bar(buf, line, &p, true);
        }
        match &items[i] {
            (Some(ti), _) => track_row(app, buf, line, *ti, Some(i + 1), true),
            (None, Some(it)) => {
                put(buf, line.x, y, 3, &format!("{:>2}", i + 1), fg(theme::DIM));
                put(buf, line.x + 4, y, line.width.saturating_sub(4), &tf!("{} · {}  (não encontrada)", it.title, crate::lingua::artista(&it.artist)), fg(theme::DIM).add_modifier(Modifier::ITALIC));
            }
            _ => {}
        }
        app.hits.push((line, Hit::PlItemRow(i)));
    }
    mini_player(app, covers, f, m);
}
