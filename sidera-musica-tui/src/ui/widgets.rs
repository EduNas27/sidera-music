// Peças do visual: texto em degradê, painéis com moldura arredondada em degradê, pílulas,
// teclinhas, barra de tempo, volume em degraus, visualizador e miniaturas em meio-blocos.
use crate::theme::{self, Palette, Rgb};
use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::UnicodeWidthStr;

pub fn fg(c: Rgb) -> Style {
    Style::default().fg(c.c())
}

/// Escreve texto cortando no fim da área (com "…").
pub fn put(buf: &mut Buffer, x: u16, y: u16, max: u16, s: &str, st: Style) -> u16 {
    if max == 0 || y >= buf.area.bottom() {
        return 0;
    }
    let s = fit(s, max as usize);
    let (nx, _) = buf.set_stringn(x, y, &s, max as usize, st);
    nx - x
}

pub fn fit(s: &str, max: usize) -> String {
    if s.width() <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut w = 0;
    for c in s.chars() {
        let cw = unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
        if w + cw + 1 > max {
            break;
        }
        out.push(c);
        w += cw;
    }
    out.push('…');
    out
}

/// Quebra um texto em linhas de até `w` colunas.
pub fn wrap(lines: &[String], w: usize) -> Vec<String> {
    let mut out = vec![];
    for l in lines {
        let mut cur = String::new();
        for word in l.split(' ') {
            if !cur.is_empty() && cur.width() + 1 + word.width() > w {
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

pub fn width(s: &str) -> u16 {
    s.width() as u16
}

/// Texto com degradê caractere a caractere.
pub fn grad_spans(s: &str, f: impl Fn(f32) -> Rgb, bold: bool) -> Vec<Span<'static>> {
    let n = s.chars().count().max(2) - 1;
    s.chars()
        .enumerate()
        .map(|(i, c)| {
            let mut st = fg(f(i as f32 / n as f32));
            if bold {
                st = st.add_modifier(Modifier::BOLD);
            }
            Span::styled(c.to_string(), st)
        })
        .collect()
}

pub fn put_grad(buf: &mut Buffer, x: u16, y: u16, max: u16, s: &str, f: impl Fn(f32) -> Rgb, bold: bool) -> u16 {
    let s = fit(s, max as usize);
    let line = Line::from(grad_spans(&s, f, bold));
    let w = line.width() as u16;
    buf.set_line(x, y, &line, max);
    w.min(max)
}

/// "T O C A N D O   A G O R A"
pub fn spaced(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

pub fn fill(buf: &mut Buffer, r: Rect, bg: Rgb) {
    let r = r.intersection(buf.area);
    for y in r.top()..r.bottom() {
        for x in r.left()..r.right() {
            let c = &mut buf[(x, y)];
            c.set_symbol(" ");
            c.set_bg(bg.c());
        }
    }
}

/// Painel: fundo levemente mais claro e moldura arredondada em degradê azul → violeta.
pub fn panel(buf: &mut Buffer, r: Rect, p: &Palette, title: Option<&str>, stars: bool, active: bool) -> Rect {
    let r = r.intersection(buf.area);
    if r.width < 4 || r.height < 2 {
        return Rect::default();
    }
    fill(buf, r, theme::PANEL);
    let dimf = if active { 1.0 } else { 0.55 };
    let col = |t: f32| theme::BG.mix(p.grad2(t), dimf);
    let w = r.width as f32 - 1.0;
    for x in r.left()..r.right() {
        let t = (x - r.left()) as f32 / w;
        let top = if x == r.left() { "╭" } else if x == r.right() - 1 { "╮" } else { "─" };
        let bot = if x == r.left() { "╰" } else if x == r.right() - 1 { "╯" } else { "─" };
        buf[(x, r.top())].set_symbol(top).set_fg(col(t).c());
        buf[(x, r.bottom() - 1)].set_symbol(bot).set_fg(col((t + 0.25).min(1.0)).c());
    }
    for y in r.top() + 1..r.bottom() - 1 {
        let t = (y - r.top()) as f32 / r.height as f32 * 0.25;
        buf[(r.left(), y)].set_symbol("│").set_fg(col(t).c());
        buf[(r.right() - 1, y)].set_symbol("│").set_fg(col(0.75 + t).c());
    }
    if stars && r.width > 10 {
        buf[(r.left() + 2, r.top())].set_symbol("✦").set_fg(theme::STAR.mix(theme::BG, 0.25).c());
        buf[(r.right() - 3, r.bottom() - 1)].set_symbol("✧").set_fg(p.accent2.mix(theme::STAR, 0.4).c());
        if r.height > 6 {
            buf[(r.right() - 1, r.top() + 2)].set_symbol("✧").set_fg(p.accent2.mix(theme::BG, 0.35).c());
        }
    }
    if let Some(t) = title {
        let tx = r.left() + if stars { 4 } else { 2 };
        let max = r.width.saturating_sub(if stars { 7 } else { 4 });
        let s = format!(" {t} ");
        put(buf, tx, r.top(), max, &s, fg(if active { theme::TEXT } else { theme::MUTED }).add_modifier(Modifier::BOLD));
    }
    Rect { x: r.x + 2, y: r.y + 1, width: r.width.saturating_sub(4), height: r.height.saturating_sub(2) }
}

/// Pílula em degradê: ◖ texto ◗
pub fn pill(buf: &mut Buffer, x: u16, y: u16, s: &str, p: &Palette, max: u16) -> u16 {
    let s = fit(s, max.saturating_sub(2) as usize);
    let n = s.chars().count().max(2) - 1;
    if max < 3 {
        return 0;
    }
    buf[(x, y)].set_symbol("◖").set_fg(theme::PALE.mix(p.accent, 0.45).c()).set_bg(theme::BG.c());
    let mut cx = x + 1;
    for (i, c) in s.chars().enumerate() {
        let t = i as f32 / n as f32;
        let bg = theme::PALE.mix(p.accent, 0.45).mix(p.accent2, t);
        let mut b = [0u8; 4];
        buf[(cx, y)].set_symbol(c.encode_utf8(&mut b)).set_fg(theme::BG.c()).set_bg(bg.c()).set_style(Style::default().add_modifier(Modifier::BOLD));
        cx += unicode_width::UnicodeWidthChar::width(c).unwrap_or(1) as u16;
    }
    buf[(cx, y)].set_symbol("◗").set_fg(p.accent2.c()).set_bg(Color::Reset);
    cx + 1 - x
}

/// Teclinha: ▕ tecla ▏ com a tecla em azul.
pub fn keycap(buf: &mut Buffer, x: u16, y: u16, key: &str, p: &Palette) -> u16 {
    let edge = theme::KEYBG.mix(p.accent, 0.35);
    buf.set_string(x, y, "▕", fg(edge));
    let w = buf.set_stringn(x + 1, y, key, 20, Style::default().fg(p.accent.mix(theme::PALE, 0.2).c()).bg(theme::KEYBG.c()).add_modifier(Modifier::BOLD)).0;
    buf.set_string(w, y, "▏", fg(edge));
    w + 1 - x
}

/// Chip (etiqueta) com fundo.
pub fn chip(buf: &mut Buffer, x: u16, y: u16, s: &str, color: Rgb, max: u16) -> u16 {
    if max < 3 {
        return 0;
    }
    let s = fit(&format!(" {s} "), max as usize);
    buf.set_string(x, y, &s, Style::default().fg(color.c()).bg(theme::KEYBG.c()));
    width(&s)
}

/// Barra de tempo: preenchida em degradê até a bolinha ◉, pontilhada depois.
pub fn progress(buf: &mut Buffer, r: Rect, frac: f64, p: &Palette, glow: bool) {
    if r.width < 3 {
        return;
    }
    let w = r.width as usize;
    let k = ((w - 1) as f64 * frac.clamp(0.0, 1.0)).round() as usize;
    for i in 0..w {
        let x = r.x + i as u16;
        let cell = &mut buf[(x, r.y)];
        if i < k {
            let t = i as f32 / w as f32;
            cell.set_symbol("━").set_fg(p.grad3(0.15 + t * 0.85).c());
        } else if i == k {
            cell.set_symbol("◉").set_fg(theme::WHITE.c());
            if glow {
                cell.set_style(Style::default().add_modifier(Modifier::BOLD));
                if i > 0 {
                    buf[(x - 1, r.y)].set_fg(p.accent2.mix(theme::WHITE, 0.5).c());
                }
            }
        } else {
            cell.set_symbol("┄").set_fg(theme::DIM.c());
        }
    }
}

/// Volume em degraus ▁▂▃▄▅▆▇█
pub fn volume(buf: &mut Buffer, x: u16, y: u16, v: f32, p: &Palette) -> u16 {
    const S: [&str; 8] = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let lit = (v * 8.0).round() as usize;
    for (i, s) in S.iter().enumerate() {
        let c = if i < lit { p.grad3(0.2 + i as f32 / 10.0) } else { theme::DIM.mix(theme::BG, 0.4) };
        buf[(x + i as u16, y)].set_symbol(s).set_fg(c.c());
    }
    8
}

const EIGHTHS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

/// Cor do visualizador: violeta (base) → azul → branco (topo).
fn viz_color(p: &Palette, t: f32) -> Rgb {
    if t < 0.55 { p.accent2.mix(p.accent, t / 0.55) } else { p.accent.mix(theme::WHITE, (t - 0.55) / 0.45) }
}

/// Barras subindo a partir da base de `r`, mais um reflexo espelhado que vai sumindo em `refl`.
/// `larg` e `vao`: colunas de cada barra e entre elas.
pub fn viz_bars(buf: &mut Buffer, r: Rect, refl: Rect, bars: &[f32], p: &Palette, larg: u16, vao: u16) {
    if r.width == 0 || r.height == 0 || bars.is_empty() {
        return;
    }
    let step = larg + vao;
    let n = (r.width + vao) as usize / step as usize;
    if n == 0 {
        return;
    }
    // o que sobra dos lados fica igual
    let x0 = r.x + (r.width + vao - n as u16 * step) / 2;
    let h = r.height as f32;
    for i in 0..n {
        let x = x0 + i as u16 * step;
        let v = bars[i * bars.len() / n].clamp(0.0, 1.0);
        let total = v * h * 8.0;
        for row in 0..r.height {
            let y = r.bottom() - 1 - row;
            let filled = total - row as f32 * 8.0;
            if filled <= 0.0 {
                continue;
            }
            let k = (filled.min(8.0)).round() as usize;
            let t = (row as f32 + 0.5) / h;
            for xx in x..x + larg {
                buf[(xx, y)].set_symbol(EIGHTHS[k]).set_fg(viz_color(p, t).c());
            }
        }
        // reflexo
        for row in 0..refl.height {
            let y = refl.y + row;
            let filled = total - row as f32 * 8.0;
            if filled <= 0.0 {
                break;
            }
            let fade = 0.62 + 0.3 * (row as f32 / refl.height.max(1) as f32);
            let c = viz_color(p, (row as f32 + 0.5) / h).mix(theme::BG, fade);
            let sym = if filled >= 8.0 { "█" } else if filled >= 4.0 { "▀" } else { "▔" };
            for xx in x..x + larg {
                buf[(xx, y)].set_symbol(sym).set_fg(c.c());
            }
        }
    }
}

/// Ondas: linha em braille (2×4 pontos por célula) e reflexo apagado.
pub fn viz_wave(buf: &mut Buffer, r: Rect, refl: Rect, wave: &[(f32, f32)], p: &Palette) {
    if r.width == 0 || r.height == 0 || wave.is_empty() {
        return;
    }
    onda(buf, r, wave, false, |y| viz_color(p, 0.25 + (1.0 - y) * 0.6));
    // reflexo: a onda toda espelhada, achatada em `refl` e se apagando
    if refl.height > 0 {
        onda(buf, refl, wave, true, |y| viz_color(p, 0.25 + y * 0.6).mix(theme::BG, 0.62 + 0.3 * y));
    }
}

/// Linha da onda em pontos braille dentro de `r`; `vira` espelha na vertical. `cor` recebe a altura (0 em cima).
fn onda(buf: &mut Buffer, r: Rect, wave: &[(f32, f32)], vira: bool, cor: impl Fn(f32) -> Rgb) {
    let (w, h) = (r.width as usize * 2, r.height as usize * 4);
    let mut dots = vec![0u8; r.width as usize * r.height as usize];
    let to_y = |v: f32| (((1.0 - v.clamp(-1.0, 1.0)) / 2.0) * (h - 1) as f32).round() as usize;
    let spans: Vec<(usize, usize)> = (0..w)
        .map(|i| {
            let (lo, hi) = wave[i * wave.len() / w];
            if vira { (to_y(-lo), to_y(-hi)) } else { (to_y(hi), to_y(lo)) }
        })
        .collect();
    let bits = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
    for x in 0..w {
        // liga com a coluna seguinte para a linha não ter buracos
        let (mut a, mut b) = spans[x];
        if x + 1 < w {
            let (na, nb) = spans[x + 1];
            a = a.min(nb);
            b = b.max(na);
        }
        for y in a..=b.min(h - 1) {
            dots[(y / 4) * r.width as usize + x / 2] |= bits[y % 4][x % 2];
        }
    }
    for (i, d) in dots.iter().enumerate().filter(|(_, d)| **d != 0) {
        let (cx, cy) = (i % r.width as usize, i / r.width as usize);
        let ch = char::from_u32(0x2800 + *d as u32).unwrap_or(' ');
        let mut b = [0u8; 4];
        buf[(r.x + cx as u16, r.y + cy as u16)].set_symbol(ch.encode_utf8(&mut b)).set_fg(cor((cy as f32 + 0.5) / r.height as f32).c());
    }
}

/// Miniatura em meio-blocos a partir de pixels (w × 2h).
pub fn halfblock(buf: &mut Buffer, r: Rect, px: &[Rgb], pw: usize, ph: usize) {
    if pw == 0 || ph == 0 {
        return;
    }
    for cy in 0..r.height as usize {
        for cx in 0..r.width as usize {
            let sx = cx * pw / r.width as usize;
            let top = (cy * 2) * ph / (r.height as usize * 2);
            let bot = (cy * 2 + 1) * ph / (r.height as usize * 2);
            let a = px[top.min(ph - 1) * pw + sx];
            let b = px[bot.min(ph - 1) * pw + sx];
            buf[(r.x + cx as u16, r.y + cy as u16)].set_symbol("▀").set_fg(a.c()).set_bg(b.c());
        }
    }
}

/// Capa vazia: moldura com ♫.
pub fn cover_placeholder(buf: &mut Buffer, r: Rect, p: &Palette) {
    for y in r.top()..r.bottom() {
        for x in r.left()..r.right() {
            let t = ((x - r.left()) as f32 / r.width.max(1) as f32 + (y - r.top()) as f32 / r.height.max(1) as f32) / 2.0;
            buf[(x, y)].set_symbol(" ").set_bg(theme::PANEL.mix(p.grad2(t), 0.28).c());
        }
    }
    if r.width > 2 && r.height > 0 {
        let cx = r.x + r.width / 2;
        let cy = r.y + r.height / 2;
        buf[(cx, cy)].set_symbol("♫").set_fg(theme::PALE.c());
    }
}

/// Brilho suave em volta de uma área (halo que se mistura ao fundo), sem passar de `clip`.
pub fn glow(buf: &mut Buffer, r: Rect, clip: Rect, p: &Palette, rings: u16) {
    let reach = rings as f32 * 2.2 + 1.0; // em "colunas"; uma linha vale ~2 colunas
    let ext_x = reach.ceil() as u16;
    let ext_y = (reach / 2.0).ceil() as u16;
    let outer = Rect { x: r.x.saturating_sub(ext_x), y: r.y.saturating_sub(ext_y), width: r.width + ext_x * 2, height: r.height + ext_y * 2 }
        .intersection(buf.area)
        .intersection(clip);
    for y in outer.top()..outer.bottom() {
        for x in outer.left()..outer.right() {
            if r.contains((x, y).into()) {
                continue;
            }
            let dx = if x < r.left() { (r.left() - x) as f32 } else if x >= r.right() { (x - r.right() + 1) as f32 } else { 0.0 };
            let dy = if y < r.top() { (r.top() - y) as f32 } else if y >= r.bottom() { (y - r.bottom() + 1) as f32 } else { 0.0 };
            let d = (dx * dx + (dy * 2.0) * (dy * 2.0)).sqrt();
            if d >= reach {
                continue;
            }
            let a = 0.30 * (1.0 - d / reach).powf(2.2);
            let t = ((x as f32 - r.x as f32) / r.width.max(1) as f32).clamp(0.0, 1.0);
            let cell = &mut buf[(x, y)];
            let base = match cell.bg {
                Color::Rgb(r, g, b) => Rgb(r, g, b),
                _ => theme::PANEL,
            };
            cell.set_bg(base.mix(p.grad2(t), a).c());
        }
    }
}

/// Texto em tamanho dobrado (2 colunas × 2 linhas por letra), com o protocolo de texto do Kitty
/// (OSC 66). Só para letras de uma coluna; veja `cabe_grande`.
pub fn put_grande(buf: &mut Buffer, x: u16, y: u16, s: &str, f: impl Fn(f32) -> Rgb) {
    let n = s.chars().count().max(2) - 1;
    for (i, c) in s.chars().enumerate() {
        let cx = x + i as u16 * 2;
        if cx + 1 >= buf.area.right() || y + 1 >= buf.area.bottom() {
            continue;
        }
        if c == ' ' {
            // sem estrelas do céu entre as palavras
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                buf[(cx + dx, y + dy)].set_symbol(" ");
            }
            continue;
        }
        let cell = &mut buf[(cx, y)];
        cell.set_symbol(&format!("\x1b]66;s=2;{c}\x1b\\")).set_fg(f(i as f32 / n as f32).c());
        cell.modifier.insert(Modifier::BOLD);
        cell.set_diff_option(CellDiffOption::ForcedWidth(std::num::NonZeroU16::new(2).unwrap()));
        // as outras três células são cobertas pela letra: o ratatui não pode escrever nelas
        for (dx, dy) in [(1, 0), (0, 1), (1, 1)] {
            buf[(cx + dx, y + dy)].set_symbol(" ").set_diff_option(CellDiffOption::Skip);
        }
    }
}
pub fn cabe_grande(s: &str) -> bool {
    s.chars().all(|c| !c.is_control() && unicode_width::UnicodeWidthChar::width(c) == Some(1))
}

/// Número em círculo ①②③…
pub fn circled(n: usize) -> String {
    if (1..=20).contains(&n) { char::from_u32(0x2460 + n as u32 - 1).unwrap().to_string() } else { format!("{n}") }
}
