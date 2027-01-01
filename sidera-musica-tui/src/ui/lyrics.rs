// Letra da música em Tocando agora: no lugar de "A seguir" (Clássico) ou grande (layout Letra).
use super::player::put_centro;
use super::widgets::*;
use crate::app::{App, Hit};
use crate::keys::Action;
use crate::lyrics::Letra;
use crate::theme::{self, Rgb};
use ratatui::Frame;
use ratatui::layout::Rect;

/// O que dizer quando a música não tem letra.
fn sem_letra(app: &App) -> [(String, Rgb); 3] {
    [
        (t!("Esta música não tem letra.").to_string(), theme::TEXT),
        (tf!("{} escolhe um arquivo .lrc ou .txt para ela.", app.keys.label(Action::Tocar)), theme::MUTED),
        (t!("Ou deixe um .lrc com o mesmo nome da música na pasta dela.").to_string(), theme::MUTED),
    ]
}

/// Texto de uma linha (as vazias das sincronizadas são trechos sem canto).
fn texto(l: &Letra, i: usize) -> &str {
    let t = l.linhas[i].1.as_str();
    if t.is_empty() && l.sincronizada { "♫" } else { t }
}

fn cabecalho(app: &App) -> String {
    let mut s = format!("{}  ✧", spaced(t!("LETRA")));
    if let Some((letra, origem)) = app.letra.as_ref().and_then(|l| l.letra.as_ref()) {
        s.push_str(&format!("   {}{}", origem.nome(), if letra.sincronizada { "" } else { t!(" · sem tempo") }));
    }
    s
}

pub fn draw(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let atual = app.letra_linha();
    let tocando = app.letra.as_ref().and_then(|l| l.letra.as_ref()).and_then(|l| l.0.atual(app.player.shared.pos()));
    let mut hits = vec![];
    let buf = f.buffer_mut();
    put(buf, r.x, r.y, r.width, &cabecalho(app), fg(theme::MUTED));
    let area = Rect { x: r.x, y: r.y + 2, width: r.width.saturating_sub(1), height: r.height.saturating_sub(2) };
    match app.letra.as_ref().map(|l| (l, l.letra.as_ref())) {
        Some((l, None)) if l.carregando => {
            put(buf, area.x, area.y, area.width, t!("Procurando a letra…"), fg(theme::MUTED));
        }
        Some((l, Some((letra, _)))) => {
            let n = letra.linhas.len();
            let h = area.height as usize;
            // a linha em destaque fica no meio
            let top = atual.unwrap_or(0).saturating_sub(h / 2).min(n.saturating_sub(h));
            for (vi, i) in (top..n).take(h).enumerate() {
                let line = Rect { x: area.x, y: area.y + vi as u16, width: area.width, height: 1 };
                let texto = texto(letra, i);
                if l.sel.map(|s| s.0) == Some(i) {
                    super::sel_bar(buf, line, &p, true);
                }
                if tocando == Some(i) {
                    put_grad(buf, line.x + 1, line.y, line.width - 1, texto, |t| p.grad3(t * 0.95), true);
                } else if letra.sincronizada {
                    // as linhas longe da atual vão se apagando
                    let d = i.abs_diff(atual.unwrap_or(0)) as f32;
                    let base = if tocando.is_some_and(|t| i < t) { theme::DIM } else { theme::MUTED };
                    put(buf, line.x + 1, line.y, line.width - 1, texto, fg(base.mix(theme::BG, (d / 24.0).min(0.35))));
                } else {
                    put(buf, line.x + 1, line.y, line.width - 1, texto, fg(theme::TEXT));
                }
                hits.push((line, Hit::LyricLine(i)));
            }
        }
        _ => {
            for (i, (s, c)) in sem_letra(app).iter().enumerate() {
                put(buf, area.x, area.y + i as u16, area.width, s, fg(*c));
            }
        }
    }
    app.hits.extend(hits);
}

/// Quanto uma linha se apaga perto das bordas (0 no meio, quase 1 na ponta).
fn borda(y: i32, r: Rect) -> f32 {
    let meio = r.height as f32 / 2.0;
    let d = ((y - r.y as i32) as f32 + 0.5 - meio).abs() / meio.max(1.0);
    ((d - 0.45) / 0.55).clamp(0.0, 1.0).powf(1.2) * 0.94
}

/// Layout Letra: a linha atual no meio, maior e em degradê; as outras se apagam até as bordas.
pub fn grande(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let buf = f.buffer_mut();
    put(buf, r.x + 1, r.y, r.width, &cabecalho(app), fg(theme::DIM));
    let area = Rect { x: r.x, y: r.y + 2, width: r.width, height: r.height.saturating_sub(2) };
    if area.height == 0 || area.width < 8 {
        return;
    }
    let foco = app.letra_linha();
    let Some(l) = app.letra.as_ref().filter(|l| l.letra.is_some()) else {
        let y = area.y + area.height.saturating_sub(5) / 2;
        if app.letra.as_ref().is_some_and(|l| l.carregando) {
            put_centro(buf, area, y, t!("Procurando a letra…"), fg(theme::MUTED));
            return;
        }
        let msg = sem_letra(app);
        let mut y = y;
        for (s, c) in msg {
            for l in wrap(&[s], area.width as usize - 2) {
                if y < area.bottom() {
                    put_centro(buf, area, y, &l, fg(c));
                }
                y += 1;
            }
            y += u16::from(area.height >= 8);
        }
        return;
    };
    let Some((letra, _)) = &l.letra else { return };
    let tocando = letra.atual(app.player.shared.pos());
    let sel = l.sel.map(|s| s.0);
    let larg = area.width as usize - 2;
    let vao = i32::from(area.height >= 14);
    // tamanho dobrado só na linha que toca, e nunca embaixo de um aviso ou janela
    let dobra = app.texto_grande && app.modal.is_none() && app.toast.is_none();
    // (linhas já quebradas, em tamanho dobrado?)
    let blocos: Vec<(Vec<String>, bool)> = (0..letra.linhas.len())
        .map(|i| {
            let t = [texto(letra, i).to_string()];
            if dobra && tocando == Some(i) && cabe_grande(&t[0]) {
                let v = wrap(&t, larg / 2);
                if v.len() <= 2 && v.iter().all(|s| s.chars().count() <= larg / 2) {
                    return (v, true);
                }
            }
            (wrap(&t, larg), false)
        })
        .collect();
    let altura = |b: &(Vec<String>, bool)| b.0.len() as i32 * if b.1 { 2 } else { 1 };
    let i0 = foco.unwrap_or(0).min(blocos.len() - 1);
    let antes: i32 = blocos[..i0].iter().map(|b| altura(b) + vao).sum();
    let h = area.height as i32;
    let mut y = (h - altura(&blocos[i0])) / 2 - antes;
    let total: i32 = blocos.iter().map(|b| altura(b) + vao).sum::<i32>() - vao;
    if !letra.sincronizada {
        // sem tempos é um texto comum: ocupa a tela toda, sem começar no meio
        y = if total <= h { (h - total) / 2 } else { y.clamp(h - total, 0) };
    }
    let some = letra.sincronizada || total > h;
    y += area.y as i32;
    let mut hits = vec![];
    for (i, b) in blocos.iter().enumerate() {
        let passo = if b.1 { 2 } else { 1 };
        for s in &b.0 {
            if y >= area.y as i32 && y + passo <= area.bottom() as i32 {
                let yy = y as u16;
                let line = Rect { x: area.x, y: yy, width: area.width, height: 1 };
                let apaga = if some { borda(y, area) } else { 0.0 };
                if sel == Some(i) {
                    super::sel_bar(buf, line, &p, true);
                }
                if b.1 {
                    put_grande(buf, area.x + 1, yy, s, |t| p.grad3(t * 0.95));
                } else if tocando == Some(i) {
                    put_grad(buf, area.x + 1, yy, larg as u16, s, |t| p.grad3(t * 0.95).mix(theme::BG, if sel.is_some() { apaga } else { 0.0 }), true);
                } else {
                    let base = if !letra.sincronizada || sel == Some(i) {
                        theme::TEXT
                    } else if tocando.is_some_and(|t| i < t) {
                        theme::DIM.mix(theme::BG, 0.2)
                    } else {
                        theme::MUTED.mix(theme::TEXT, 0.35)
                    };
                    put(buf, area.x + 1, yy, larg as u16, s, fg(base.mix(theme::BG, apaga)));
                }
                hits.push((Rect { height: passo as u16, ..line }, Hit::LyricLine(i)));
            }
            y += passo;
        }
        y += vao;
    }
    app.hits.extend(hits);
}
