// Desenho das três linhas de baixo do teclado ABNT2, com a função de cada tecla (sem modificador).
// Usa o mapa atual: as teclas trocadas em F9 aparecem trocadas aqui também.
use super::widgets::*;
use crate::app::App;
use crate::keys::Tipo;
use crate::theme::{self, Palette, Rgb};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

/// cabe o nome da função embaixo de cada tecla?
fn wide(w: u16) -> bool {
    w >= ROWS[0].iter().map(|k| k.2).sum()
}

/// Altura do desenho com a legenda. Larga: tecla, função e espaço; estreita: só tecla e espaço.
pub fn height(w: u16) -> u16 {
    if wide(w) { 10 } else { 7 }
}

fn color(t: Tipo, p: &Palette) -> Rgb {
    match t {
        Tipo::Reproducao => p.accent.mix(theme::WHITE, 0.25),
        Tipo::Navegacao => Rgb(94, 214, 190),
        Tipo::Lista => theme::PINK,
        Tipo::Tela => theme::STAR,
    }
}

/// (o que está escrito na tecla, nome no mapa; vazio = modificador, largura)
type Key = (&'static str, &'static str, u16);
const ROWS: [&[Key]; 3] = [
    &[
        ("Caps", "", 6), ("A", "a", 7), ("S", "s", 7), ("D", "d", 7), ("F", "f", 7), ("G", "g", 7), ("H", "h", 7), ("J", "j", 7), ("K", "k", 7), ("L", "l", 7),
        ("Ç", "ç", 7), ("~", "~", 5), ("Enter", "Enter", 8),
    ],
    &[
        ("Shift", "", 7), ("\\", "\\", 6), ("Z", "z", 7), ("X", "x", 7), ("C", "c", 7), ("V", "v", 7), ("B", "b", 7), ("N", "n", 7), ("M", "m", 7), (",", ",", 7),
        (".", ".", 7), (";", ";", 6), ("/", "/", 7),
    ],
    &[
        ("Ctrl", "", 7), ("Super", "", 7), ("Alt", "", 6), (n!("Espaço"), "Space", 30), ("AltGr", "", 7), ("←", "Left", 8), ("↑", "Up", 8), ("↓", "Down", 8), ("→", "Right", 8),
    ],
];

/// Desenha a partir da linha `skip` (a ajuda rola inteira).
pub fn draw(app: &App, buf: &mut Buffer, r: Rect, skip: usize) {
    let p = app.palette;
    let line = |i: usize| (i >= skip && i - skip < r.height as usize).then(|| r.y + (i - skip) as u16);
    // numa janela estreita, só as teclas (sem o nome da função)
    let wide = wide(r.width);
    let step = if wide { 3 } else { 2 };
    for (ri, row) in ROWS.iter().enumerate() {
        let mut x = r.x;
        for (label, name, w) in row.iter() {
            let w = if wide { *w } else { width(crate::lingua::t(label)) + 3 };
            let label = &crate::lingua::t(label);
            if x + w > r.right() {
                break;
            }
            let action = app.keys.action(name).or_else(|| app.keys.sequence(name)).filter(|_| !name.is_empty());
            let c = match action {
                Some(a) => color(a.tipo(), &p),
                None if name.is_empty() => p.accent2.mix(theme::WHITE, 0.2),
                None => theme::DIM,
            };
            if let Some(y) = line(ri * step) {
                let bg = theme::KEYBG.mix(c, 0.22);
                for xx in x..x + w - 1 {
                    buf[(xx, y)].set_symbol(" ").set_bg(bg.c());
                }
                put(buf, x + (w - 1 - width(label).min(w - 1)) / 2, y, w - 1, label, Style::default().fg(c.c()).add_modifier(Modifier::BOLD));
            }
            if let (true, Some(y), Some(a)) = (wide, line(ri * step + 1), action) {
                let s = a.curto();
                put(buf, x + (w - 1).saturating_sub(width(s)) / 2, y, w, s, fg(c.mix(theme::BG, 0.25)));
            }
            x += w;
        }
    }
    if let Some(y) = line(height(r.width) as usize - 1) {
        let mut x = r.x;
        for t in Tipo::TODOS {
            x += put(buf, x, y, r.right().saturating_sub(x), "■ ", fg(color(t, &p)));
            x += put(buf, x, y, r.right().saturating_sub(x), t.nome(), fg(theme::MUTED)) + 3;
        }
        x += put(buf, x, y, r.right().saturating_sub(x), "■ ", fg(p.accent2.mix(theme::WHITE, 0.2)));
        put(buf, x, y, r.right().saturating_sub(x), t!("Modificadores"), fg(theme::MUTED));
    }
}
