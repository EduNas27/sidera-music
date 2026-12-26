// Identidade visual do Sidera no terminal: paleta, degradês, cores do Noctalia/da capa
// e a adaptação para terminais com menos recursos (256 cores, 16 cores, ASCII, sem fonte de símbolos).
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use std::collections::HashSet;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn hex(s: &str) -> Option<Rgb> {
        let s = s.trim().trim_start_matches('#');
        if s.len() < 6 {
            return None;
        }
        let v = u32::from_str_radix(&s[..6], 16).ok()?;
        Some(Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }
    pub fn mix(self, o: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Rgb(m(self.0, o.0), m(self.1, o.1), m(self.2, o.2))
    }
    pub fn c(self) -> Color {
        Color::Rgb(self.0, self.1, self.2)
    }
    fn hsl(self) -> (f32, f32, f32) {
        let (r, g, b) = (self.0 as f32 / 255.0, self.1 as f32 / 255.0, self.2 as f32 / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        if max == min {
            return (0.0, 0.0, l);
        }
        let d = max - min;
        let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        let h = if max == r {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        } / 6.0;
        (h, s, l)
    }
    fn from_hsl(h: f32, s: f32, l: f32) -> Rgb {
        if s == 0.0 {
            let v = (l * 255.0) as u8;
            return Rgb(v, v, v);
        }
        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        let f = |mut t: f32| {
            if t < 0.0 {
                t += 1.0
            }
            if t > 1.0 {
                t -= 1.0
            }
            let v = if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * (2.0 / 3.0 - t) * 6.0
            } else {
                p
            };
            (v * 255.0).round() as u8
        };
        Rgb(f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
    }
    /// Deixa a cor viva e clara o bastante para destacar sobre o fundo escuro.
    pub fn vivid(self) -> Rgb {
        let (h, s, l) = self.hsl();
        Rgb::from_hsl(h, s.max(0.55), l.clamp(0.58, 0.72))
    }
    /// Gira o matiz (para achar o "par" violeta de uma cor de destaque).
    pub fn rotate(self, deg: f32) -> Rgb {
        let (h, s, l) = self.hsl();
        Rgb::from_hsl((h + deg / 360.0).rem_euclid(1.0), s, l)
    }
}

pub const BG: Rgb = Rgb(0x07, 0x0B, 0x18);
pub const GLOW: Rgb = Rgb(0x12, 0x22, 0x4A);
pub const STAR: Rgb = Rgb(0xC9, 0xDC, 0xFF);
pub const WHITE: Rgb = Rgb(0xEE, 0xF3, 0xFF);
pub const TEXT: Rgb = Rgb(0xD6, 0xE2, 0xFF);
pub const MUTED: Rgb = Rgb(0x7D, 0x8C, 0xB3);
pub const DIM: Rgb = Rgb(0x46, 0x52, 0x75);
pub const PANEL: Rgb = Rgb(0x0B, 0x12, 0x26);
pub const ROW: Rgb = Rgb(0x0E, 0x16, 0x2D);
pub const KEYBG: Rgb = Rgb(0x14, 0x1E, 0x3C);
pub const PALE: Rgb = Rgb(0xC9, 0xDC, 0xFF);
pub const BLUE: Rgb = Rgb(0x5B, 0x8C, 0xFF);
pub const VIOLET: Rgb = Rgb(0x9B, 0x7B, 0xFF);
pub const PINK: Rgb = Rgb(0xFF, 0x7A, 0xB6);

/// Cores em uso (mudam com a cor de destaque).
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub accent: Rgb,
    pub accent2: Rgb,
}
impl Default for Palette {
    fn default() -> Self {
        Palette { accent: BLUE, accent2: VIOLET }
    }
}
impl Palette {
    pub fn from_accent(a: Rgb) -> Palette {
        if a == BLUE {
            return Palette::default();
        }
        let a = a.vivid();
        Palette { accent: a, accent2: a.rotate(28.0) }
    }
    /// pálido → azul → violeta (o degradê do Sidera)
    pub fn grad3(&self, t: f32) -> Rgb {
        if t < 0.5 { PALE.mix(self.accent, t * 2.0) } else { self.accent.mix(self.accent2, (t - 0.5) * 2.0) }
    }
    /// azul → violeta
    pub fn grad2(&self, t: f32) -> Rgb {
        self.accent.mix(self.accent2, t)
    }
}

/// Cor de destaque do Noctalia (~/.config/noctalia/colors.json), se existir.
pub fn noctalia_accent() -> Option<Rgb> {
    let p = crate::util::home().join(".config/noctalia/colors.json");
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
    for k in ["mPrimary", "primary"] {
        if let Some(s) = v.get(k).and_then(|x| x.as_str()) {
            if let Some(c) = Rgb::hex(s) {
                return Some(c);
            }
        }
    }
    None
}

/// Cor de destaque tirada da capa: média das cores mais vivas.
pub fn cover_accent(p: &Path) -> Option<Rgb> {
    let img = image::open(p).ok()?.thumbnail(32, 32).to_rgb8();
    let mut best: Vec<(f32, Rgb)> = img
        .pixels()
        .map(|px| {
            let c = Rgb(px[0], px[1], px[2]);
            let (_, s, l) = c.hsl();
            (s * (1.0 - (l - 0.5).abs() * 1.6).max(0.0), c)
        })
        .collect();
    best.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let top = &best[..best.len().min(64)];
    if top.is_empty() || top[0].0 < 0.08 {
        return None;
    }
    let n = top.len() as u32;
    let (r, g, b) = top.iter().fold((0u32, 0u32, 0u32), |a, (_, c)| (a.0 + c.0 as u32, a.1 + c.1 as u32, a.2 + c.2 as u32));
    Some(Rgb((r / n) as u8, (g / n) as u8, (b / n) as u8).vivid())
}

// ---------- adaptação ao terminal ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorDepth {
    True,
    C256,
    C16,
}

#[derive(Clone, Debug)]
pub struct Render {
    pub depth: ColorDepth,
    pub ascii: bool,
    pub utf8: bool,
    /// símbolos que a fonte não tem (trocados por substitutos)
    pub missing: HashSet<char>,
}

fn to_256(r: u8, g: u8, b: u8) -> u8 {
    // cinzas
    if r == g && g == b {
        if r < 8 {
            return 16;
        }
        if r > 248 {
            return 231;
        }
        return 232 + ((r as u16 - 8) * 24 / 247) as u8;
    }
    let q = |v: u8| if v < 48 { 0 } else if v < 115 { 1 } else { ((v as u16 - 35) / 40) as u8 };
    16 + 36 * q(r) + 6 * q(g) + q(b)
}

fn to_16(r: u8, g: u8, b: u8) -> Color {
    let l = (r as u16 + g as u16 + b as u16) / 3;
    let bright = l > 150;
    let max = r.max(g).max(b);
    if max < 40 {
        return Color::Black;
    }
    let th = max as u16 * 6 / 10;
    let (hr, hg, hb) = (r as u16 > th, g as u16 > th, b as u16 > th);
    match (hr, hg, hb) {
        (true, true, true) => if bright { Color::White } else { Color::Gray },
        (false, false, true) => if bright { Color::LightBlue } else { Color::Blue },
        (true, false, true) => if bright { Color::LightMagenta } else { Color::Magenta },
        (false, true, true) => if bright { Color::LightCyan } else { Color::Cyan },
        (true, false, false) => if bright { Color::LightRed } else { Color::Red },
        (false, true, false) => if bright { Color::LightGreen } else { Color::Green },
        (true, true, false) => if bright { Color::LightYellow } else { Color::Yellow },
        _ => if l < 60 { Color::Black } else { Color::DarkGray },
    }
}

/// Substituto de um símbolo quando a fonte não o tem (ainda Unicode simples).
pub fn fallback_symbol(c: char) -> Option<char> {
    Some(match c {
        '✦' => '*',
        '✧' => '+',
        '˚' => '°',
        '◉' => '●',
        '◎' => '○',
        '◖' => '▌',
        '◗' => '▐',
        '⏮' => '«',
        '⏭' => '»',
        '⏸' => '‖',
        '⇄' => '~',
        '↻' => '↺',
        '♥' => '♡',
        '♫' => '♪',
        '▤' => '≡',
        '◆' => '·',
        '☾' => '○',
        '①'..='⑳' => '•',
        _ => return None,
    })
}

/// Troca por ASCII (sem UTF-8 ou no console sem interface).
pub fn ascii_symbol(c: char) -> char {
    match c {
        '─' | '━' | '┄' | '┈' | '╌' | '⎯' => '-',
        '│' | '┃' | '┆' | '▕' | '▏' | '‖' => '|',
        '╭' | '╮' | '╰' | '╯' | '┌' | '┐' | '└' | '┘' | '├' | '┤' | '┬' | '┴' | '┼' => '+',
        '✦' | '✧' | '★' | '☆' => '*',
        '·' | '˚' | '•' | '°' => '.',
        '◉' | '●' => 'o',
        '◎' | '○' => 'o',
        '◖' | '▌' => '[',
        '◗' | '▐' => ']',
        '⏮' => '<',
        '⏭' => '>',
        '⏸' => '=',
        '▶' | '►' => '>',
        '◀' => '<',
        '⇄' => '~',
        '↻' | '↺' => '@',
        '♥' | '♡' => '*',
        '♫' | '♪' => '#',
        '▤' | '≡' => '=',
        '◆' => '-',
        '←' | '‹' | '«' => '<',
        '→' | '›' | '»' => '>',
        '✓' | '✔' => '+',
        '—' | '–' | '∓' => '-',
        '“' | '”' | '„' => '"',
        '■' => '#',
        '▬' => '=',
        '▸' => '>',
        '▾' => 'v',
        '¹' => '1',
        '✗' | '✘' => 'x',
        '⌕' => '/',
        '☾' => '(',
        '♦' => '-',
        '↑' => '^',
        '↓' => 'v',
        '−' => '-',
        '…' => '.',
        '×' => 'x',
        '＋' => '+',
        '▁' | '▂' => '_',
        '▃' | '▄' => '=',
        '▅' | '▆' => '#',
        '▇' | '█' | '▀' => '#',
        '▔' => '-',
        '①'..='⑳' => '#',
        c if (c as u32) < 128 => c,
        c => {
            let s = crate::util::strip_accent(c);
            if (s as u32) < 128 { s } else if ('\u{2800}'..='\u{28FF}').contains(&c) { if c == '\u{2800}' { ' ' } else { '.' } } else { '?' }
        }
    }
}

impl Render {
    /// Ajusta o quadro já desenhado ao que o terminal suporta.
    pub fn adapt(&self, buf: &mut Buffer) {
        if self.depth == ColorDepth::True && !self.ascii && self.missing.is_empty() {
            return;
        }
        let area = buf.area;
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let cell = &mut buf[(x, y)];
                if cell.diff_option != ratatui::buffer::CellDiffOption::None {
                    continue;
                }
                match self.depth {
                    ColorDepth::True => {}
                    ColorDepth::C256 => {
                        if let Color::Rgb(r, g, b) = cell.fg {
                            cell.fg = Color::Indexed(to_256(r, g, b));
                        }
                        if let Color::Rgb(r, g, b) = cell.bg {
                            cell.bg = Color::Indexed(to_256(r, g, b));
                        }
                    }
                    ColorDepth::C16 => {
                        // fundo no console: preto, ou um azul só para destaques (abas, botões, seleção),
                        // para os degradês não virarem duas cores no meio de uma palavra
                        let hi = match cell.bg {
                            Color::Rgb(r, g, b) => r.max(g).max(b) >= 110,
                            _ => false,
                        };
                        if let Color::Rgb(..) = cell.bg {
                            cell.bg = if hi { Color::Blue } else { Color::Black };
                        }
                        if let Color::Rgb(r, g, b) = cell.fg {
                            let c = to_16(r, g, b);
                            cell.fg = if hi {
                                match c {
                                    Color::Black | Color::DarkGray => Color::Black,
                                    _ => Color::White,
                                }
                            } else {
                                c
                            };
                        }
                    }
                }
                let sym = cell.symbol();
                let mut chars = sym.chars();
                if let (Some(c), None) = (chars.next(), chars.next()) {
                    if self.ascii && !c.is_ascii() {
                        let keep_letter = self.utf8 && c.is_alphabetic();
                        if !keep_letter {
                            let mut b = [0u8; 4];
                            cell.set_symbol(ascii_symbol(c).encode_utf8(&mut b));
                        }
                    } else if self.missing.contains(&c) {
                        if let Some(f) = fallback_symbol(c) {
                            let mut b = [0u8; 4];
                            cell.set_symbol(f.encode_utf8(&mut b));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cores() {
        assert_eq!(Rgb::hex("#5B8CFF"), Some(BLUE));
        assert_eq!(BLUE.to_hex(), "#5B8CFF");
        assert_eq!(to_256(0, 0, 0), 16);
        assert_eq!(to_256(255, 255, 255), 231);
        assert_eq!(ascii_symbol('╭'), '+');
        assert_eq!(ascii_symbol('ç'), 'c');
    }
    #[test]
    fn simbolos_da_interface_tem_versao_ascii() {
        // tudo o que as telas desenham precisa virar algo legível no console (nunca "?")
        let usados = "—“”∓■▬▸▾¹└▏▕✦✧★·˚•°◉●◎○◖◗▌▐⏮⏭⏸▶◀⇄↻↺♥♡♫♪▤≡◆←→↑↓‹›«»−…×＋✓✗⌕☾▁▂▃▄▅▆▇█▀▔①②⑳╭╮╰╯─━│┃├┤┄";
        for c in usados.chars() {
            let a = ascii_symbol(c);
            assert!(a.is_ascii() && a != '?', "{c} → {a}");
        }
    }
}
