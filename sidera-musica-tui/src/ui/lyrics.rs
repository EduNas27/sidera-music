// Letra da música em Tocando agora (no lugar de "A seguir").
use super::widgets::*;
use crate::app::{App, Hit};
use crate::keys::Action;
use crate::theme;
use ratatui::Frame;
use ratatui::layout::Rect;

pub fn draw(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let atual = app.letra_linha();
    let tocando = app.letra.as_ref().and_then(|l| l.letra.as_ref()).and_then(|l| l.0.atual(app.player.shared.pos()));
    let mut hits = vec![];
    let buf = f.buffer_mut();
    let area = Rect { x: r.x, y: r.y + 2, width: r.width.saturating_sub(1), height: r.height.saturating_sub(2) };
    let mut head = format!("{}  ✧", spaced("LETRA"));
    match app.letra.as_ref().map(|l| (l, l.letra.as_ref())) {
        Some((l, None)) if l.carregando => {
            put(buf, area.x, area.y, area.width, "Procurando a letra…", fg(theme::MUTED));
        }
        Some((l, Some((letra, origem)))) => {
            head.push_str(&format!("   {}{}", origem.nome(), if letra.sincronizada { "" } else { " · sem tempo" }));
            let n = letra.linhas.len();
            let h = area.height as usize;
            // a linha em destaque fica no meio
            let top = atual.unwrap_or(0).saturating_sub(h / 2).min(n.saturating_sub(h));
            for (vi, i) in (top..n).take(h).enumerate() {
                let line = Rect { x: area.x, y: area.y + vi as u16, width: area.width, height: 1 };
                let texto = &letra.linhas[i].1;
                let texto = if texto.is_empty() && letra.sincronizada { "♫" } else { texto.as_str() };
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
            let k = app.keys.label(Action::Tocar);
            for (i, (s, c)) in [
                ("Esta música não tem letra.".to_string(), theme::TEXT),
                (format!("{k} escolhe um arquivo .lrc ou .txt para ela."), theme::MUTED),
                ("Ou deixe um .lrc com o mesmo nome da música na pasta dela.".to_string(), theme::MUTED),
            ]
            .iter()
            .enumerate()
            {
                put(buf, area.x, area.y + i as u16, area.width, s, fg(*c));
            }
        }
    }
    put(buf, r.x, r.y, r.width, &head, fg(theme::MUTED));
    app.hits.extend(hits);
}
