// Janelas: confirmar, digitar, formulários (tags e PC da rede), escolher playlist, primeira abertura.
use super::widgets::*;
use crate::app::{App, FieldKind, Hit, Modal, PaletteRow};
use crate::keys;
use crate::sleep;
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

/// Quebra um texto em linhas de até `w` colunas.
fn wrap(lines: &[String], w: usize) -> Vec<String> {
    let mut out = vec![];
    for l in lines {
        let mut cur = String::new();
        for word in l.split(' ') {
            if !cur.is_empty() && unicode_width::UnicodeWidthStr::width(cur.as_str()) + 1 + unicode_width::UnicodeWidthStr::width(word) > w {
                out.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        out.push(cur);
    }
    out
}

fn frame(f: &mut Frame, area: Rect, w: u16, h: u16, title: &str, p: &theme::Palette) -> Rect {
    let w = w.min(area.width.saturating_sub(4));
    let h = h.min(area.height.saturating_sub(2));
    let r = Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 2, width: w, height: h };
    // sombra
    let buf = f.buffer_mut();
    for y in r.top() + 1..(r.bottom() + 1).min(area.bottom()) {
        for x in r.left() + 2..(r.right() + 2).min(area.right()) {
            buf[(x, y)].set_bg(theme::Rgb(5, 8, 18).c()).set_fg(theme::DIM.mix(theme::BG, 0.6).c());
        }
    }
    let inner = panel(buf, r, p, None, true, true);
    put_grad(buf, inner.x, inner.y, inner.width, title, |t| p.grad3(t * 0.9), true);
    Rect { x: inner.x, y: inner.y + 2, width: inner.width, height: inner.height.saturating_sub(2) }
}

fn buttons(app: &mut App, f: &mut Frame, r: Rect, labels: &[&str], sel: Option<usize>) {
    let p = app.palette;
    let buf = f.buffer_mut();
    let y = r.bottom().saturating_sub(1);
    let mut x = r.x;
    for (i, l) in labels.iter().enumerate() {
        let start = x;
        x += if sel == Some(i) || (sel.is_none() && i == 0) { pill(buf, x, y, &format!(" {l} "), &p, r.right() - x) } else { chip(buf, x, y, l, theme::PALE, r.right() - x) };
        app.hits.push((Rect { x: start, y, width: x - start, height: 1 }, Hit::ModalBtn(i)));
        x += 2;
    }
}

pub fn draw(app: &mut App, f: &mut Frame, area: Rect) {
    let p = app.palette;
    let Some(m) = app.modal.take() else { return };
    match &m {
        Modal::Message { title, lines } => {
            let lines = wrap(lines, 64);
            let r = frame(f, area, 70, lines.len() as u16 + 7, title, &p);
            for (i, l) in lines.iter().enumerate() {
                put(f.buffer_mut(), r.x, r.y + i as u16, r.width, l, fg(theme::TEXT));
            }
            buttons(app, f, r, &["OK"], Some(0));
        }
        Modal::Confirm { title, text, yes, sel, .. } => {
            let text = wrap(text, 64);
            let r = frame(f, area, 70, text.len() as u16 + 7, title, &p);
            for (i, l) in text.iter().enumerate() {
                put(f.buffer_mut(), r.x, r.y + i as u16, r.width, l, fg(theme::TEXT));
            }
            buttons(app, f, r, &[yes.as_str(), "Cancelar"], Some(*sel));
        }
        Modal::Prompt { title, hint, value, .. } => {
            let r = frame(f, area, 76, 9, title, &p);
            let buf = f.buffer_mut();
            put(buf, r.x, r.y, r.width, hint, fg(theme::MUTED));
            let fy = r.y + 2;
            for x in r.left()..r.right() {
                buf[(x, fy)].set_bg(theme::KEYBG.c());
            }
            let shown = if width(value) + 3 > r.width { format!("…{}", value.chars().rev().take(r.width as usize - 4).collect::<Vec<_>>().into_iter().rev().collect::<String>()) } else { value.clone() };
            let w = put(buf, r.x + 1, fy, r.width - 2, &shown, fg(theme::WHITE));
            if r.x + 1 + w < r.right() {
                buf[(r.x + 1 + w, fy)].set_symbol("▏").set_fg(p.accent.mix(theme::WHITE, 0.4).c());
            }
            app.hits.push((Rect { x: r.x, y: fy, width: r.width, height: 1 }, Hit::ModalRow(0)));
            buttons(app, f, r, &["OK", "← cancela"], Some(0));
        }
        Modal::Form { title, fields, sel, note, .. } => {
            let r = frame(f, area, 80, fields.len() as u16 + 8, title, &p);
            let lw = fields.iter().map(|x| width(x.label)).max().unwrap_or(10) + 2;
            for (i, fl) in fields.iter().enumerate() {
                let buf = f.buffer_mut();
                let y = r.y + i as u16;
                let active = i == *sel;
                put(buf, r.x, y, lw, fl.label, if active { fg(p.accent.mix(theme::WHITE, 0.3)).add_modifier(Modifier::BOLD) } else { fg(theme::MUTED) });
                let vx = r.x + lw;
                let vw = r.width.saturating_sub(lw);
                for x in vx..vx + vw {
                    buf[(x, y)].set_bg(if active { theme::KEYBG.mix(p.accent, 0.12) } else { theme::KEYBG }.c());
                }
                let shown = match fl.kind {
                    FieldKind::Password => "•".repeat(fl.value.chars().count()),
                    FieldKind::Toggle => if fl.value == "sim" { "◉ sim".into() } else { "○ não".into() },
                    FieldKind::Choice(_) => format!("‹ {} ›", fl.value),
                    FieldKind::Text => fl.value.clone(),
                };
                let w = put(buf, vx + 1, y, vw.saturating_sub(2), &shown, fg(theme::WHITE));
                if active && matches!(fl.kind, FieldKind::Text | FieldKind::Password) && vx + 1 + w < vx + vw {
                    buf[(vx + 1 + w, y)].set_symbol("▏").set_fg(p.accent.mix(theme::WHITE, 0.4).c());
                }
                app.hits.push((Rect { x: r.x, y, width: r.width, height: 1 }, Hit::ModalRow(i)));
            }
            let buf = f.buffer_mut();
            put(buf, r.x, r.y + fields.len() as u16 + 1, r.width, note, fg(theme::DIM));
            put(buf, r.x, r.y + fields.len() as u16 + 2, r.width, "↑↓ campo · Espaço alterna · Ctrl+S salva · Ctrl+H apaga · ← cancela", fg(theme::DIM));
            buttons(app, f, r, &["Salvar", "Cancelar"], (*sel == fields.len()).then_some(1));
        }
        Modal::PickPlaylist { items, sel } => {
            let n = app.store.playlists.len() + 1;
            let r = frame(f, area, 60, (n as u16 + 7).min(area.height - 2), &format!("Adicionar {} a…", util::plural(items.len(), "música", "músicas")), &p);
            let buf = f.buffer_mut();
            let h = r.height.saturating_sub(1) as usize;
            let off = sel.saturating_sub(h.saturating_sub(1));
            for (vi, i) in (off..n).take(h).enumerate() {
                let y = r.y + vi as u16;
                let line = Rect { x: r.x, y, width: r.width, height: 1 };
                if i == *sel {
                    super::sel_bar(buf, line, &p, true);
                }
                let name = if i == 0 { "＋ Nova playlist…".to_string() } else { app.store.playlists[i - 1].name.clone() };
                put(buf, r.x + 1, y, r.width - 2, &name, fg(if i == 0 { p.accent } else { theme::TEXT }));
                app.hits.push((line, Hit::ModalBtn(i)));
            }
        }
        Modal::FirstRun { cands, sel } => {
            let h = cands.len() as u16 + 13;
            let r = frame(f, area, 76, h, "✦ Bem-vindo ao Sidera Música", &p);
            let buf = f.buffer_mut();
            put(buf, r.x, r.y, r.width, "Quais pastas de música usar? Dá para mudar depois em F9 › Fontes.", fg(theme::TEXT));
            if cands.is_empty() {
                put(buf, r.x, r.y + 2, r.width, "Nenhuma pasta de música padrão encontrada (~/Músicas, ~/Música, ~/Music).", fg(theme::MUTED));
            }
            for (i, (pth, on)) in cands.iter().enumerate() {
                let y = r.y + 2 + i as u16;
                let line = Rect { x: r.x, y, width: r.width, height: 1 };
                if i == *sel {
                    super::sel_bar(buf, line, &p, true);
                }
                put(buf, r.x + 1, y, 4, if *on { "◉" } else { "○" }, fg(if *on { p.accent } else { theme::DIM }));
                put(buf, r.x + 4, y, r.width - 5, &util::tilde(pth), fg(theme::TEXT));
                app.hits.push((line, Hit::ModalRow(i)));
            }
            let oy = r.y + 3 + cands.len() as u16;
            let opts = ["Continuar com as marcadas", "Escolher outra pasta…", "Pular"];
            for (k, o) in opts.iter().enumerate() {
                let y = oy + k as u16;
                let line = Rect { x: r.x, y, width: r.width, height: 1 };
                if cands.len() + k == *sel {
                    super::sel_bar(buf, line, &p, true);
                }
                put(buf, r.x + 1, y, r.width - 2, o, fg(if k == 0 { p.accent.mix(theme::WHITE, 0.3) } else { theme::TEXT }));
                app.hits.push((line, Hit::ModalBtn(k)));
            }
            put(buf, r.x, oy + 4, r.width, "Espaço marca · ↑↓ escolhe · Enter confirma · ← pula", fg(theme::DIM));
            buttons(app, f, r, &["Continuar", "Outra pasta…", "Pular"], Some(0));
        }
        Modal::KeyCapture(a) => {
            let r = frame(f, area, 60, 8, "Trocar tecla", &p);
            let buf = f.buffer_mut();
            put(buf, r.x, r.y, r.width, &format!("Aperte a nova tecla para: {}", a.nome()), fg(theme::TEXT));
            put(buf, r.x, r.y + 1, r.width, &format!("Agora: {}", app.keys.all_labels(*a)), fg(theme::MUTED));
            put(buf, r.x, r.y + 3, r.width, "Depois dá para confirmar ou cancelar · Esc desiste", fg(theme::DIM));
        }
        Modal::KeyConfirm { action, key, conflict, sel } => {
            let k = keys::pretty(key);
            let r = frame(f, area, 72, if conflict.is_some() { 12 } else { 10 }, "Trocar tecla", &p);
            let buf = f.buffer_mut();
            let mut y = r.y;
            let w = put(buf, r.x, y, r.width, &format!("{}  →  ", action.nome()), fg(theme::TEXT));
            keycap(buf, r.x + w, y, &k, &p);
            y += 1;
            let mut opts = vec!["Confirmar".to_string()];
            if let Some(b) = conflict {
                put(buf, r.x, y, r.width, &format!("Já é usada por: {}", b.nome()), fg(theme::PINK));
                y += 1;
                opts = vec![format!("Trocar as duas de lugar ({} fica com {})", b.nome(), app.keys.label(*action)), "Usar só aqui (a outra perde esta tecla)".into()];
            }
            opts.push("Cancelar".into());
            option_list(app, f, Rect { y: y + 1, height: r.bottom().saturating_sub(y + 1), ..r }, &opts, *sel);
        }
        Modal::Timer { sel } => {
            let r = frame(f, area, 50, sleep::OPCOES.len() as u16 + 7, "☾ Timer para dormir", &p);
            put(f.buffer_mut(), r.x, r.y, r.width, "O volume baixa aos poucos no último minuto.", fg(theme::MUTED));
            let opts: Vec<String> = sleep::OPCOES.iter().map(|o| o.0.to_string()).collect();
            option_list(app, f, Rect { y: r.y + 2, height: r.height.saturating_sub(2), ..r }, &opts, *sel);
        }
        Modal::Palette { .. } => {}
    }
    let m = match m {
        Modal::Palette { query, rows, sel, mut scroll } => {
            palette(app, f, area, &query, &rows, sel, &mut scroll);
            Modal::Palette { query, rows, sel, scroll }
        }
        m => m,
    };
    app.modal = Some(m);
}

/// Opções uma por linha, com a escolhida em destaque.
fn option_list(app: &mut App, f: &mut Frame, r: Rect, opts: &[String], sel: usize) {
    let p = app.palette;
    let buf = f.buffer_mut();
    for (i, o) in opts.iter().enumerate().take(r.height as usize) {
        let line = Rect { x: r.x, y: r.y + i as u16, width: r.width, height: 1 };
        if i == sel {
            super::sel_bar(buf, line, &p, true);
        }
        put(buf, r.x + 1, line.y, r.width.saturating_sub(2), o, fg(if i == sel { theme::WHITE } else { theme::TEXT }));
        app.hits.push((line, Hit::ModalBtn(i)));
    }
}

/// Paleta de comandos: campo de texto, funções com a tecla ao lado e o que bate na biblioteca.
fn palette(app: &mut App, f: &mut Frame, area: Rect, query: &str, rows: &[PaletteRow], sel: usize, scroll: &mut usize) {
    let p = app.palette;
    let r = frame(f, area, 78, 24, "✦ Comandos", &p);
    if r.height < 3 {
        return;
    }
    let buf = f.buffer_mut();
    for x in r.left()..r.right() {
        buf[(x, r.y)].set_bg(theme::KEYBG.c());
    }
    let x = r.x + 1 + put(buf, r.x + 1, r.y, 2, "⌕ ", fg(p.accent));
    let max = r.right().saturating_sub(x + 1);
    if query.is_empty() {
        put(buf, x + 1, r.y, max.saturating_sub(1), "função, música, álbum ou artista…", fg(theme::DIM));
    }
    let w = put(buf, x, r.y, max, query, fg(theme::WHITE));
    buf[((x + w).min(r.right() - 1), r.y)].set_symbol("▏").set_fg(p.accent.mix(theme::WHITE, 0.4).c());
    let lr = Rect { x: r.x, y: r.y + 2, width: r.width, height: r.height.saturating_sub(3) };
    if rows.is_empty() {
        put(buf, lr.x + 1, lr.y, lr.width, "Nada encontrado.", fg(theme::MUTED));
    }
    super::scroll_to(sel, scroll, lr.height as usize);
    for (vi, i) in (*scroll..rows.len()).take(lr.height as usize).enumerate() {
        let line = Rect { x: lr.x, y: lr.y + vi as u16, width: lr.width, height: 1 };
        if i == sel {
            super::sel_bar(buf, line, &p, true);
        }
        let (icon, text, sub, key) = match &rows[i] {
            PaletteRow::Funcao(a) => ("✦", a.nome().to_string(), String::new(), app.keys.label(*a)),
            PaletteRow::Musica(t) => match app.tracks.get(*t) {
                Some(t) => ("♫", t.info.title.clone(), t.info.artist.clone(), "música".into()),
                None => continue,
            },
            PaletteRow::Album(_, a, b) => ("◎", a.clone(), b.clone(), "álbum".into()),
            PaletteRow::Artista(_, a) => ("◉", a.clone(), String::new(), "artista".into()),
        };
        let kw = width(&key) + 3;
        let func = matches!(rows[i], PaletteRow::Funcao(_));
        put(buf, line.x + 1, line.y, 2, icon, fg(if func { theme::DIM } else { p.accent }));
        let room = line.width.saturating_sub(kw + 5);
        let tw = put(buf, line.x + 3, line.y, room, &text, fg(if i == sel { theme::WHITE } else { theme::TEXT }));
        if !sub.is_empty() && room > tw + 4 {
            put(buf, line.x + 5 + tw, line.y, room - tw - 2, &sub, fg(theme::MUTED));
        }
        if func {
            keycap(buf, line.right() - kw, line.y, &key, &p);
        } else {
            put(buf, line.right() - kw + 1, line.y, kw, &key, fg(theme::DIM));
        }
        app.hits.push((line, Hit::ModalBtn(i)));
    }
    put(f.buffer_mut(), r.x + 1, r.bottom() - 1, r.width, "↑↓ escolhe · Enter executa · Ctrl+H apaga · ← fecha", fg(theme::DIM));
}
