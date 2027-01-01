// F4 Tocando agora, em 5 layouts (Shift+M): Clássico, Centralizado, Letra, Palco e Zen.
use super::player::*;
use super::widgets::*;
use super::{Covers, scroll_to, sel_bar, track_row_as, zebra};
use crate::app::{AUTO_PLAYLISTS, Aba, App, Hit};
use crate::config::Layout;
use crate::keys::Action;
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

pub fn draw(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    match app.layout {
        Layout::Classico => classico(app, covers, f, r),
        Layout::Centralizado => centralizado(app, covers, f, r),
        Layout::Letra => letra(app, covers, f, r),
        Layout::Palco => palco(app, covers, f, r),
        // o Zen usa a janela inteira, sem as abas (ui::draw)
        Layout::Zen => zen(app, covers, f, r),
    }
}

/// Uma linha dentro de `r`.
fn linha(r: Rect, y: u16) -> Rect {
    Rect { y, height: 1, ..r }
}

// ---------- 1. Clássico ----------
fn classico(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    // esquerda: capa + visualizador (só se sobrar largura para o resto)
    let left_w = if r.width < 80 || r.height < 12 { 0 } else { (r.width * 42 / 100).max(30) };
    if left_w > 0 {
        let inner = panel(f.buffer_mut(), Rect { x: r.x + 1, y: r.y, width: left_w, height: r.height }, &p, None, true, true);
        let l = pilha(Medidas {
            h: inner.height,
            capa_w: inner.width.saturating_sub(4),
            capa_h: u16::MAX,
            ratio: covers.font_ratio(),
            linhas: 0,
            vaos: 0,
            viz: app.cfg.visualizador_ligado && app.now.is_some(),
            esp_max: 1,
        });
        capa_e_viz(app, covers, f, inner, &l, 2);
    } else {
        atualiza_viz(app, 24);
    }

    // direita
    let c = Rect { x: r.x + left_w + 2, y: r.y, width: r.width.saturating_sub(left_w + 3), height: r.height };
    let Some(t) = app.now.clone() else {
        nada_tocando(app, f.buffer_mut(), c, c.y + c.height.saturating_sub(4) / 2);
        return;
    };
    // cabeçalho, título, artista, etiquetas e o painel do meio; embaixo, "A seguir" com o que couber
    let ar = r.height >= 24;
    let ph = if ar { 7 } else { 5 };
    let fixo = if ar { 9 + ph } else { 5 + ph };
    let start = app.queue.pos.map(|p| p + 1).unwrap_or(0);
    let faltam = app.queue.items.len().saturating_sub(start) as u16;
    // linha livre, título "A SEGUIR" e linha livre
    let espaco = r.height.saturating_sub(fixo + 3);
    let row_h = if faltam.min(4) * 2 <= espaco { 2 } else { 1 };
    let n_ups = faltam.min(espaco / row_h);
    let baixo = if app.cfg.letra { r.height.saturating_sub(fixo) } else { 3 + (n_ups * row_h).max(1) };
    // pouca coisa na fila: a coluna fica no meio, na altura da capa
    let mut y = r.y + r.height.saturating_sub(fixo + baixo) / 2;
    let tx = Rect { x: c.x + 1, width: c.width.saturating_sub(2), ..c };
    let buf = f.buffer_mut();
    if ar {
        y += 1;
        put(buf, tx.x, y, tx.width, &format!("{}  ✧", spaced(t!("TOCANDO AGORA"))), fg(theme::MUTED));
        y += 2;
    }
    titulo(app, buf, tx, y, &t, false);
    y += 1 + u16::from(ar);
    artista(app, buf, tx, y, &t, false, true);
    y += 2;
    etiquetas(app, buf, tx, y, &t, false, false);
    y += 1 + u16::from(ar);

    // painel do meio: tempo, controles, volume
    let pr = Rect { x: c.x, y, width: c.width, height: ph.min(r.bottom().saturating_sub(y)) };
    let inner = panel(f.buffer_mut(), pr, &p, None, false, true);
    let buf = f.buffer_mut();
    let passo = if ar { 2 } else { 1 };
    if inner.height >= 1 {
        tempo(app, buf, linha(inner, inner.y));
    }
    if inner.height > passo {
        controles(app, buf, linha(inner, inner.y + passo), &TODOS, true, 4);
    }
    if inner.height > passo * 2 {
        let y2 = inner.y + passo * 2;
        let mut x = inner.x + put(buf, inner.x, y2, 12, t!("volume "), fg(theme::MUTED));
        x += volume_em(app, buf, x, y2) + 3;
        let eq = if app.cfg.eq.ligado { format!("eq {}", crate::lingua::t(&app.cfg.eq.predefinicao)) } else { t!("eq desligado").into() };
        x += put(buf, x, y2, inner.right().saturating_sub(x), &eq, fg(if app.cfg.eq.ligado { p.accent2.mix(theme::WHITE, 0.3) } else { theme::DIM })) + 4;
        let sp = tf!("velocidade {}×", util::fmt_speed(app.cfg.velocidade));
        put(buf, x, y2, inner.right().saturating_sub(x), &sp, fg(theme::MUTED));
    }
    y = pr.bottom() + 1;

    // letra no lugar de "A seguir"
    if app.cfg.letra {
        if y + 2 < r.bottom() {
            super::lyrics::draw(app, f, Rect { x: tx.x, y, width: tx.width + 1, height: r.bottom() - y });
        }
        return;
    }
    if y + 2 >= r.bottom() {
        return;
    }
    put(buf, tx.x, y, tx.width, &format!("{}  ✧", spaced(t!("A SEGUIR"))), fg(theme::MUTED));
    y += 2;
    if faltam == 0 {
        put(buf, tx.x, y, tx.width, t!("Nada na fila depois desta."), fg(theme::DIM));
    }
    let ratio = covers.font_ratio();
    let ups: Vec<u64> = app.queue.items.iter().skip(start).take(n_ups as usize).copied().collect();
    for (i, id) in ups.iter().enumerate() {
        let Some(&ti) = app.by_id.get(id) else { continue };
        let t = app.tracks[ti].clone();
        put(f.buffer_mut(), tx.x, y, 2, &circled(i + 2), fg(p.accent.mix(theme::WHITE, 0.2)));
        let tr = Rect { x: tx.x + 3, y, width: (row_h as f32 * ratio).round() as u16, height: row_h };
        covers.mini(f, tr, t.info.cover.as_deref(), &p);
        let buf = f.buffer_mut();
        let x = tr.right() + 2;
        let dur = util::fmt_dur(t.info.duration);
        let w = tx.right().saturating_sub(x + width(&dur) + 1);
        let tw = put(buf, x, y, w, &t.info.title, fg(theme::TEXT).add_modifier(Modifier::BOLD)) + 2;
        if row_h > 1 {
            put(buf, x, y + 1, w, crate::lingua::artista(&t.info.artist), fg(theme::MUTED));
        } else {
            put(buf, x + tw, y, w.saturating_sub(tw), crate::lingua::artista(&t.info.artist), fg(theme::MUTED));
        }
        put(buf, tx.right().saturating_sub(width(&dur)), y, width(&dur), &dur, fg(theme::MUTED));
        app.hits.push((Rect { x: c.x, y, width: c.width, height: row_h }, Hit::UpNext(i)));
        y += row_h;
    }
}

// ---------- 2. Centralizado ----------
fn centralizado(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let pw = if app.cfg.painel_fila { (r.width * 32 / 100).clamp(30, 62).min(r.width / 2) } else { 0 };
    if pw > 0 {
        painel(app, f, Rect { x: r.right() - pw - 1, y: r.y, width: pw, height: r.height });
    }
    let c = Rect { x: r.x + 1, y: r.y, width: r.width - pw - 2, height: r.height };
    coluna(app, covers, f, c);
}

/// Coluna central: capa, visualizador, título, artista, tempo, controles e volume.
fn coluna(app: &mut App, covers: &mut Covers, f: &mut Frame, c: Rect) {
    let l = pilha(Medidas {
        h: c.height,
        capa_w: c.width.saturating_sub(6),
        capa_h: u16::MAX,
        ratio: covers.font_ratio(),
        linhas: 5,
        vaos: 4,
        viz: app.cfg.visualizador_ligado && app.now.is_some(),
        esp_max: 2,
    });
    let mut y = capa_e_viz(app, covers, f, c, &l, 3) + l.esp;
    let buf = f.buffer_mut();
    let Some(t) = app.now.clone() else {
        nada_tocando(app, buf, c, y);
        return;
    };
    let tx = Rect { x: c.x + 1, width: c.width.saturating_sub(2), ..c };
    // tempo e controles: a largura da capa, sem ficar pequenos demais
    let w = (l.capa_w + 4).max(56).min(tx.width);
    let bar = Rect { x: meio(tx, w), width: w, ..c };
    titulo(app, buf, tx, y, &t, true);
    artista(app, buf, tx, y + 1, &t, true, false);
    y += 2 + l.esp;
    tempo(app, buf, linha(bar, y));
    y += 1 + l.esp;
    controles(app, buf, linha(bar, y), &TODOS, true, 4);
    y += 1 + l.esp;
    volume_centro(app, buf, linha(bar, y));
}

/// Painel "Fila / Playlists" do Centralizado.
fn painel(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let i = panel(f.buffer_mut(), r, &p, None, true, true);
    if i.height < 4 {
        return;
    }
    let buf = f.buffer_mut();
    // abas
    let mut x = i.x;
    for (a, nome) in [(Aba::Fila, t!("Fila")), (Aba::Playlists, t!("Playlists"))] {
        let w = if a == app.painel_aba { pill(buf, x, i.y, &format!(" {nome} "), &p, i.right().saturating_sub(x)) } else { put(buf, x + 1, i.y, i.right().saturating_sub(x + 1), nome, fg(theme::MUTED)) + 2 };
        app.hits.push((Rect { x, y: i.y, width: w, height: 1 }, Hit::PainelAba(a)));
        x += w + 1;
    }
    let k = app.keys.label(Action::AbaSeguinte);
    if x + width(&k) + 2 <= i.right() {
        keycap(buf, i.right() - width(&k) - 2, i.y, &k, &p);
    }
    // de onde a fila veio
    match app.fila_de() {
        Some(n) => {
            let w = put(buf, i.x, i.y + 1, i.width, t!("tocando da playlist "), fg(theme::MUTED));
            put(buf, i.x + w, i.y + 1, i.width.saturating_sub(w), &n, fg(p.accent2.mix(theme::WHITE, 0.35)).add_modifier(Modifier::ITALIC | Modifier::BOLD));
        }
        None => {
            let total: f64 = app.queue.items.iter().filter_map(|id| app.track(*id)).map(|t| t.info.duration).sum();
            put(buf, i.x, i.y + 1, i.width, &format!("{} · {}", util::plural(app.queue.items.len(), t!("música"), t!("músicas")), util::fmt_long(total)), fg(theme::MUTED));
        }
    }
    let lista = Rect { y: i.y + 3, height: i.height.saturating_sub(3), ..i };
    if app.painel_aba == Aba::Playlists {
        return painel_playlists(app, f, lista);
    }
    // embaixo da fila, as playlists (até um terço da altura)
    let ph = if lista.height >= 12 { (app.pl_count() as u16 + 2).min(lista.height * 2 / 5) } else { 0 };
    let fila = Rect { height: lista.height - ph - u16::from(ph > 0), ..lista };
    painel_fila(app, f, fila);
    if ph > 0 {
        let y = fila.bottom() + 1;
        put(f.buffer_mut(), i.x, y, i.width, &format!("{}  ✧", spaced(t!("PLAYLISTS"))), fg(theme::MUTED));
        painel_playlists(app, f, Rect { y: y + 2, height: ph - 2, ..i });
    }
}

fn painel_fila(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let buf = f.buffer_mut();
    let vis = app.queue_visible();
    if vis.is_empty() {
        let s = if app.queue.items.is_empty() { t!("A fila está vazia.").to_string() } else { tf!("Nenhuma favorita · {} mostra todas", app.keys.label(Action::SoFavoritas)) };
        put(buf, r.x, r.y, r.width, &s, fg(theme::DIM));
        return;
    }
    // a seleção acompanha a música, a não ser que o usuário tenha andado na lista
    if app.painel_pos != app.queue.pos {
        if app.painel_pos.is_none() || app.painel_pos == Some(app.q_sel) || app.q_sel >= app.queue.items.len() {
            app.q_sel = app.queue.pos.unwrap_or(0);
        }
        app.painel_pos = app.queue.pos;
    }
    let h = r.height as usize;
    scroll_to(vis.iter().position(|i| *i == app.q_sel).unwrap_or(0), &mut app.q_scroll, h);
    app.q_scroll = app.q_scroll.min(vis.len().saturating_sub(h));
    for (vi, &i) in vis.iter().skip(app.q_scroll).take(h).enumerate() {
        let line = linha(r, r.y + vi as u16);
        zebra(buf, line, i);
        if i == app.q_sel {
            sel_bar(buf, line, &p, true);
        }
        match app.by_id.get(&app.queue.items[i]) {
            Some(&ti) => track_row_as(app, buf, line, ti, Some(i + 1), false, app.queue.pos == Some(i) && app.now.is_some()),
            None => {
                put(buf, line.x + 4, line.y, line.width.saturating_sub(4), t!("(não está mais na biblioteca)"), fg(theme::DIM));
            }
        }
        app.hits.push((line, Hit::QueueRow(i)));
    }
}

fn painel_playlists(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let pls = app.painel_playlists();
    let ativo = app.painel_aba == Aba::Playlists;
    app.painel_sel = app.painel_sel.min(pls.len() - 1);
    let h = r.height as usize;
    let mut top = if ativo { app.painel_scroll } else { 0 };
    if ativo {
        scroll_to(app.painel_sel, &mut top, h);
        app.painel_scroll = top;
    }
    let buf = f.buffer_mut();
    const OUVIR: &str = n!("▶ ouvir");
    for (vi, i) in (top..pls.len()).take(h).enumerate() {
        let line = linha(r, r.y + vi as u16);
        let pl = pls[i];
        let sel = ativo && i == app.painel_sel;
        if sel {
            sel_bar(buf, line, &p, true);
        }
        app.hits.push((line, Hit::PainelPl(i)));
        let icon = if pl < AUTO_PLAYLISTS.len() { ["♥", "★", "↻", "✧", "✦"][pl] } else { "♫" };
        put(buf, line.x, line.y, 1, icon, fg(if pl == 0 { theme::PINK } else { p.accent }));
        let bw = width(OUVIR) + 2;
        let bx = line.right().saturating_sub(bw);
        if sel {
            pill(buf, bx, line.y, OUVIR, &p, bw);
        } else {
            chip(buf, bx, line.y, OUVIR, p.accent.mix(theme::WHITE, 0.2), bw);
        }
        app.hits.push((Rect { x: bx, y: line.y, width: bw, height: 1 }, Hit::Ouvir(i)));
        let n = util::fmt_int(app.pl_len(pl));
        let nx = bx.saturating_sub(width(&n) + 1);
        put(buf, nx, line.y, width(&n), &n, fg(theme::MUTED));
        put(buf, line.x + 2, line.y, nx.saturating_sub(line.x + 3), &app.pl_name(pl), fg(if sel { theme::WHITE } else { theme::TEXT }));
    }
}

// ---------- 3. Letra ----------
fn letra(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let lw = (r.width * 28 / 100).clamp(24, 52);
    let inner = panel(f.buffer_mut(), Rect { x: r.x + 1, y: r.y, width: lw, height: r.height }, &p, None, true, true);
    let l = pilha(Medidas {
        h: inner.height,
        capa_w: inner.width,
        capa_h: u16::MAX,
        ratio: covers.font_ratio(),
        linhas: 4,
        vaos: 3,
        viz: app.cfg.visualizador_ligado && app.now.is_some(),
        esp_max: 2,
    });
    // o visualizador aqui é pequeno: o que ele teria a mais centraliza a coluna
    let viz = l.viz.min(4);
    let refl = l.refl.min(2);
    let l = Pilha { topo: l.topo + (l.viz + l.refl - viz - refl) / 2, viz, refl, ..l };
    let mut y = capa_e_viz(app, covers, f, inner, &l, 2) + l.esp;
    let resto = Rect { x: r.x + lw + 3, y: r.y, width: r.width.saturating_sub(lw + 4), height: r.height };
    let Some(t) = app.now.clone() else {
        nada_tocando(app, f.buffer_mut(), resto, resto.y + resto.height.saturating_sub(4) / 2);
        return;
    };
    let buf = f.buffer_mut();
    titulo(app, buf, inner, y, &t, true);
    artista(app, buf, inner, y + 1, &t, true, false);
    y += 2 + l.esp;
    tempo(app, buf, linha(inner, y));
    y += 1 + l.esp;
    controles(app, buf, linha(inner, y), &TRES, true, 4);
    super::lyrics::grande(app, f, resto);
}

// ---------- 4. Palco ----------
fn palco(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let bh = if r.height >= 24 { 6 } else { 5 };
    let br = Rect { x: r.x + 1, y: r.bottom() - bh, width: r.width.saturating_sub(2), height: bh };
    // o palco: visualizador em quase tudo, com o reflexo embaixo
    let area = Rect { x: r.x + 2, y: r.y, width: r.width.saturating_sub(4), height: r.height - bh };
    let refl_h = (area.height * 26 / 100).max(1);
    let vr = Rect { height: area.height - refl_h, ..area };
    let rr = Rect { y: vr.bottom(), height: refl_h, ..area };
    let (larg, vao) = if r.width >= 150 { (3, 1) } else { (2, 1) };
    let buf = f.buffer_mut();
    vis(app, buf, vr, rr, larg, vao);
    let my = area.y + area.height.saturating_sub(4) / 2;
    if app.now.is_none() {
        nada_tocando(app, buf, area, my);
    } else if !app.cfg.visualizador_ligado {
        put_centro(buf, area, my, &tf!("Visualizador desligado · {} liga", app.keys.label(Action::VisualizadorLigado)), fg(theme::MUTED));
    }

    // a barra
    let i = panel(f.buffer_mut(), br, &p, None, true, true);
    let Some(t) = app.now.clone() else {
        controles(app, f.buffer_mut(), linha(i, i.y + i.height / 2), &TODOS, true, 4);
        return;
    };
    let cr = Rect { width: (i.height as f32 * covers.font_ratio()).round() as u16, ..i };
    covers.draw(f, cr, t.info.cover.as_deref(), &p);
    let buf = f.buffer_mut();
    let x = cr.right() + 2;
    let resto = Rect { x, width: i.right().saturating_sub(x), ..i };
    if resto.width >= 80 {
        // título à esquerda; controles, tempo e volume no meio da barra
        let tw = resto.width * 32 / 100;
        let tit = Rect { width: tw, ..resto };
        let y = i.y + (i.height - 3) / 2;
        titulo(app, buf, tit, y, &t, false);
        artista(app, buf, tit, y + 1, &t, false, false);
        etiquetas(app, buf, tit, y + 2, &t, false, true);
        let c = Rect { x: x + tw + 2, width: resto.width - tw - VOL_W - 5, ..i };
        controles(app, buf, linha(c, y), &TODOS, true, 4);
        tempo(app, buf, linha(c, y + 2));
        volume_em(app, buf, i.right() - VOL_W, y + 2);
    } else {
        titulo(app, buf, resto, i.y, &t, false);
        if i.height >= 4 {
            artista(app, buf, resto, i.y + 1, &t, false, false);
        }
        tempo(app, buf, linha(resto, i.bottom() - 2));
        let fim = controles(app, buf, linha(Rect { width: resto.width.saturating_sub(VOL_W + 1).max(22), ..resto }, i.bottom() - 1), &TODOS, false, 3);
        if fim + 1 + VOL_W <= i.right() {
            volume_em(app, buf, i.right() - VOL_W, i.bottom() - 1);
        }
    }
}

// ---------- 5. Zen ----------
pub fn zen(app: &mut App, covers: &mut Covers, f: &mut Frame, r: Rect) {
    atualiza_viz(app, 24);
    let p = app.palette;
    let area = Rect { x: r.x + 2, y: r.y + 1, width: r.width.saturating_sub(4), height: r.height.saturating_sub(3) };
    // uma folga maior em volta, para o céu aparecer
    let l = pilha(Medidas { h: area.height, capa_w: area.width * 8 / 10, capa_h: (r.height * 62 / 100).max(3), ratio: covers.font_ratio(), linhas: 3, vaos: 2, viz: false, esp_max: 2 });
    let mut y = capa_e_viz(app, covers, f, area, &l, 4) + l.esp;
    let buf = f.buffer_mut();
    match app.now.clone() {
        Some(t) => {
            titulo(app, buf, area, y, &t, true);
            artista(app, buf, area, y + 1, &t, true, false);
            y += 2 + l.esp;
            let w = l.capa_w.max(30).min(area.width);
            let br = Rect { x: meio(area, w), y, width: w, height: 1 };
            let dur = app.duration();
            let k = if dur > 0.0 { (app.player.shared.pos() / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
            for x in br.left()..br.right() {
                let t = (x - br.x) as f32 / w as f32;
                let c = if t < k { p.grad3(0.15 + t * 0.85) } else { theme::DIM.mix(theme::BG, 0.45) };
                buf[(x, y)].set_symbol("─").set_fg(c.c());
            }
            app.hits.push((br, Hit::Seek));
        }
        None => nada_tocando(app, buf, area, y),
    }
    // cantos de baixo, quase apagados
    let st = fg(theme::DIM.mix(theme::BG, 0.3));
    let y = r.bottom() - 1;
    let dica = tf!("{} · layout   {} · teclas", app.keys.label(Action::ProximoLayout).replace('+', " "), app.keys.label_curta(Action::Ajuda));
    let lema = t!("solitude entre as estrelas ✦");
    if r.width >= width(&dica) + width(lema) + 6 {
        put(buf, r.x + 2, y, width(lema), lema, st.add_modifier(Modifier::ITALIC));
    }
    put(buf, r.right().saturating_sub(width(&dica) + 2), y, width(&dica), &dica, st);
}
