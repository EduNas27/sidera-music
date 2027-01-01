// F3 Biblioteca: árvore com linhas-guia à esquerda; o item aberto à direita; mini player embaixo.
use super::widgets::*;
use super::{Covers, compact, mini_player, scroll_to, sel_bar, square, track_row, zebra};
use crate::app::{App, Btn, Focus, Hit};
use crate::libview::{self, NodeKey};
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

pub fn draw(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    app.ensure_lib_rows();
    let p = app.palette;
    let small = compact(r);
    let mini_h = if r.height >= 24 { 4 } else { 3 };
    let body = Rect { height: r.height.saturating_sub(mini_h), ..r };
    let (lw, show_left, show_right) = if small {
        (body.width.saturating_sub(2), app.lib_focus == Focus::Left, app.lib_focus == Focus::Right)
    } else {
        ((body.width * 36 / 100).clamp(30, 60), true, true)
    };
    let lx = body.x + 1;
    if show_left {
        let lr = Rect { x: lx, y: body.y, width: lw, height: body.height };
        let inner = panel(f.buffer_mut(), lr, &p, None, true, app.lib_focus == Focus::Left);
        left(app, f, inner);
    }
    if show_right {
        let rx = if small { lx } else { lx + lw + 1 };
        let rr = Rect { x: rx, y: body.y, width: body.right().saturating_sub(rx + 1), height: body.height };
        let inner = panel(f.buffer_mut(), rr, &p, None, false, app.lib_focus == Focus::Right);
        right(app, covers, f, inner);
    }
    let mr = Rect { x: r.x + 1, y: body.bottom(), width: r.width.saturating_sub(2), height: mini_h };
    mini_player(app, covers, f, mr);
}

fn left(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let buf = f.buffer_mut();
    // busca
    let filt = if app.lib_filter.is_empty() { tf!("{} filtra a biblioteca", app.keys.label(crate::keys::Action::FiltrarBiblioteca)) } else { format!("⌕ {}", app.lib_filter) };
    put(buf, r.x, r.y, r.width, &filt, fg(if app.lib_filter.is_empty() { theme::DIM } else { theme::TEXT }));
    // abas
    let mut x = r.x;
    let ty = r.y + 2;
    for (i, t) in libview::TABS.iter().map(|t| crate::lingua::t(t)).enumerate() {
        let start = x;
        let full: u16 = libview::TABS.iter().map(|t| width(crate::lingua::t(t)) + 2).sum();
        let short = if r.width + 2 < full { t.split(' ').next().unwrap_or(t).to_string() + &t.chars().skip(2).take(3).collect::<String>() } else { t.to_string() };
        if i == app.lib_tab {
            x += put_grad(buf, x, ty, r.right().saturating_sub(x), &short, |s| p.grad3(0.1 + s * 0.6), true);
            // sublinhado
            for xx in start..x {
                if ty + 1 < r.bottom() {
                    buf[(xx, ty + 1)].set_symbol("▔").set_fg(p.grad2((xx - start) as f32 / (x - start).max(1) as f32).c());
                }
            }
        } else {
            x += put(buf, x, ty, r.right().saturating_sub(x), &short, fg(theme::MUTED));
        }
        app.hits.push((Rect { x: start, y: ty, width: x - start, height: 1 }, Hit::LibTab(i)));
        x += 2;
    }
    // árvore
    let tr = Rect { x: r.x, y: r.y + 4, width: r.width, height: r.height.saturating_sub(4) };
    let h = tr.height as usize;
    if app.lib_rows.is_empty() {
        let msg = if app.scanning { t!("Lendo a biblioteca…") } else if app.cfg.fontes.is_empty() && app.sources.is_empty() { t!("Nenhuma fonte de música. Adicione em F9 › Fontes.") } else if app.so_favoritas { t!("Nenhuma favorita por aqui.") } else { t!("Nada por aqui.") };
        put(buf, tr.x, tr.y, tr.width, msg, fg(theme::MUTED));
        return;
    }
    scroll_to(app.lib_sel, &mut app.lib_scroll, h);
    for (vi, i) in (app.lib_scroll..app.lib_rows.len()).take(h).enumerate() {
        let row = &app.lib_rows[i];
        let y = tr.y + vi as u16;
        let line = Rect { x: tr.x, y, width: tr.width, height: 1 };
        if i == app.lib_sel {
            sel_bar(buf, line, &p, app.lib_focus == Focus::Left);
        }
        let mut guide = String::new();
        for g in &row.guides {
            guide.push_str(if *g { "│  " } else { "   " });
        }
        if row.depth > 0 {
            guide.push_str(if row.last { "└─ " } else { "├─ " });
        }
        let gx = put(buf, tr.x, y, tr.width, &guide, fg(theme::DIM));
        let marker = if row.has_children { if row.expanded { "▾ " } else { "▸ " } } else { "" };
        let mx = put(buf, tr.x + gx, y, 2, marker, fg(p.accent.mix(theme::BG, 0.2)));
        let count = util::fmt_int(row.count);
        let lx = tr.x + gx + mx;
        let avail = tr.right().saturating_sub(lx + width(&count) + 2);
        let st = if i == app.lib_sel { fg(theme::WHITE).add_modifier(Modifier::BOLD) } else { fg(theme::TEXT) };
        let lw = put(buf, lx, y, avail, &row.label, st);
        if !row.sub.is_empty() && avail > lw + 4 {
            put(buf, lx + lw + 2, y, avail - lw - 2, &row.sub, fg(theme::DIM));
        }
        put(buf, tr.right() - width(&count), y, width(&count), &count, fg(if i == app.lib_sel { theme::PALE } else { theme::DIM }));
        app.hits.push((line, Hit::LibRow(i)));
    }
}

fn right(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let Some(key) = app.lib_open.clone() else {
        put(f.buffer_mut(), r.x, r.y, r.width, t!("Escolha um item à esquerda."), fg(theme::MUTED));
        return;
    };
    if app.lib_list.is_empty() {
        return;
    }
    let first = app.tracks[app.lib_list[0]].clone();
    let head_h = if r.height > 16 { 8 } else { 4 };
    let cw = ((head_h as f32) * covers.font_ratio()).round() as u16;
    let cr = square(Rect { x: r.x + 1, y: r.y, width: cw, height: head_h }, covers.font_ratio());
    glow(f.buffer_mut(), cr, r, &p, 1);
    let cover = app.lib_list.iter().find_map(|&i| app.tracks[i].info.cover.clone());
    covers.draw(f, cr, cover.as_deref(), &p);
    let buf = f.buffer_mut();
    let x = cr.right() + 3;
    let w = r.right().saturating_sub(x);
    let mut y = r.y;
    put(buf, x, y, w, &format!("{}  ✧", spaced(libview::kind_label(&key))), fg(theme::MUTED));
    y += 1;
    let title = match &key {
        NodeKey::Album(_) => first.info.album.clone(),
        NodeKey::Artist(_) => crate::lingua::artista(&first.info.album_artist).to_string(),
        NodeKey::Genre(_) => first.info.genre.clone().unwrap_or_else(|| t!("Sem gênero").into()),
        NodeKey::Folder(pth) => app.lib_rows.get(app.lib_sel).filter(|r| r.key == key).map(|r| r.label.clone()).unwrap_or_else(|| pth.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()),
    };
    put_grad(buf, x, y, w, &title, |s| p.grad3(s * 0.95), true);
    y += 1;
    let sub = match &key {
        NodeKey::Album(_) => format!("{}{}", crate::lingua::artista(&first.info.album_artist), first.info.year.map(|y| format!(" ◆ {y}")).unwrap_or_default()),
        NodeKey::Folder(pth) => util::tilde(pth),
        _ => {
            let albums: std::collections::HashSet<String> = app.lib_list.iter().map(|&i| app.tracks[i].album_key()).collect();
            util::plural(albums.len(), t!("álbum"), t!("álbuns"))
        }
    };
    put(buf, x, y, w, &sub, fg(theme::TEXT));
    if head_h > 4 {
        y += 2;
    } else {
        y += 1;
    }
    // botões
    let mut bx = x;
    let b1 = pill(buf, bx, y, t!(" ▶ tocar "), &p, w);
    app.hits.push((Rect { x: bx, y, width: b1, height: 1 }, Hit::Btn(Btn::PlayAll)));
    bx += b1 + 2;
    for (s, b) in [(t!("⇄ aleatório"), Btn::ShuffleAll), (t!("＋ playlist"), Btn::AddPlaylist)] {
        if bx + width(s) + 2 > r.right() {
            break;
        }
        let ww = chip(buf, bx, y, s, theme::PALE, r.right() - bx);
        app.hits.push((Rect { x: bx, y, width: ww, height: 1 }, Hit::Btn(b)));
        bx += ww + 2;
    }
    if head_h > 4 {
        y += 2;
        let total: f64 = app.lib_list.iter().map(|&i| app.tracks[i].info.duration).sum();
        let mut fmts: Vec<String> = app.lib_list.iter().map(|&i| app.tracks[i].info.format.clone()).collect();
        fmts.sort();
        fmts.dedup();
        let resumo = format!("{} · {} · {}", util::plural(app.lib_list.len(), t!("música"), t!("músicas")), util::fmt_long(total), fmts.join("/"));
        put(buf, x, y, w, &resumo, fg(theme::MUTED));
    }
    // lista de músicas
    let ly = r.y + head_h + 1;
    let lr = Rect { x: r.x + 1, y: ly, width: r.width.saturating_sub(2), height: r.bottom().saturating_sub(ly) };
    let h = lr.height as usize;
    scroll_to(app.list_sel, &mut app.list_scroll, h);
    let multi_album = !matches!(key, NodeKey::Album(_));
    for (vi, li) in (app.list_scroll..app.lib_list.len()).take(h).enumerate() {
        let y = lr.y + vi as u16;
        let line = Rect { x: lr.x, y, width: lr.width, height: 1 };
        zebra(buf, line, li);
        if li == app.list_sel && app.lib_focus == Focus::Right {
            sel_bar(buf, line, &p, true);
        }
        let ti = app.lib_list[li];
        let num = if multi_album { li + 1 } else { app.tracks[ti].info.track_no.max(1) as usize };
        track_row(app, buf, line, ti, Some(num), multi_album);
        app.hits.push((line, Hit::ListRow(li)));
    }
}
