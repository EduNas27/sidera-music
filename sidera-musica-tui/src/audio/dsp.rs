// Processamento de áudio feito pelo próprio app: equalizador de 10 bandas (biquads) e ReplayGain.
use crate::config::Rg;
use crate::tags::ReplayGain;

pub const EQ_FREQS: [f32; 10] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
pub const EQ_LABELS: [&str; 10] = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];

/// As mesmas predefinições do app gráfico.
pub const PRESETS: &[(&str, [f32; 10])] = &[
    (n!("Normal"), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    (n!("Grave forte"), [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    (n!("Rock"), [4.0, 3.0, 1.0, -1.0, -2.0, -1.0, 1.0, 3.0, 4.0, 4.0]),
    (n!("Pop"), [-1.0, 1.0, 3.0, 4.0, 3.0, 0.0, -1.0, -1.0, 1.0, 2.0]),
    (n!("Vocal"), [-2.0, -2.0, -1.0, 1.0, 3.0, 4.0, 3.0, 1.0, 0.0, -1.0]),
    (n!("Eletrônica"), [5.0, 4.0, 1.0, 0.0, -2.0, 1.0, 0.0, 2.0, 4.0, 5.0]),
    (n!("Clássica"), [3.0, 2.0, 1.0, 0.0, 0.0, 0.0, -1.0, 1.0, 2.0, 3.0]),
    (n!("Jazz"), [3.0, 2.0, 1.0, 2.0, -1.0, -1.0, 0.0, 1.0, 2.0, 3.0]),
    (n!("Agudo forte"), [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 5.0, 6.0]),
    (n!("Fone de ouvido"), [3.0, 2.0, 0.0, -1.0, 0.0, 1.0, 2.0, 2.0, 3.0, 2.0]),
];

#[derive(Clone, Copy, Default)]
struct Coef {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    LowShelf,
    Peak,
    HighShelf,
}

/// Fórmulas do "Audio EQ Cookbook" (as mesmas do BiquadFilterNode do navegador).
fn coef(kind: Kind, f0: f32, q: f32, gain_db: f32, rate: f32) -> Coef {
    let f0 = f0.min(rate * 0.45);
    let a = 10f32.powf(gain_db / 40.0);
    let w0 = 2.0 * std::f32::consts::PI * f0 / rate;
    let (sn, cs) = w0.sin_cos();
    let (b0, b1, b2, a0, a1, a2);
    match kind {
        Kind::Peak => {
            let alpha = sn / (2.0 * q);
            b0 = 1.0 + alpha * a;
            b1 = -2.0 * cs;
            b2 = 1.0 - alpha * a;
            a0 = 1.0 + alpha / a;
            a1 = -2.0 * cs;
            a2 = 1.0 - alpha / a;
        }
        Kind::LowShelf | Kind::HighShelf => {
            // inclinação S = 1
            let alpha = sn / 2.0 * (2f32).sqrt();
            let k = 2.0 * a.sqrt() * alpha;
            if kind == Kind::LowShelf {
                b0 = a * ((a + 1.0) - (a - 1.0) * cs + k);
                b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cs);
                b2 = a * ((a + 1.0) - (a - 1.0) * cs - k);
                a0 = (a + 1.0) + (a - 1.0) * cs + k;
                a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cs);
                a2 = (a + 1.0) + (a - 1.0) * cs - k;
            } else {
                b0 = a * ((a + 1.0) + (a - 1.0) * cs + k);
                b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cs);
                b2 = a * ((a + 1.0) + (a - 1.0) * cs - k);
                a0 = (a + 1.0) - (a - 1.0) * cs + k;
                a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cs);
                a2 = (a + 1.0) - (a - 1.0) * cs - k;
            }
        }
    }
    Coef { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0 }
}

#[derive(Clone, Copy, Default)]
struct State {
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

pub struct Equalizer {
    pub on: bool,
    gains: [f32; 10],
    pre: f32,
    rate: f32,
    coefs: [Coef; 10],
    st: [[State; 2]; 10],
}

impl Equalizer {
    pub fn new(rate: f32) -> Self {
        let mut e = Equalizer { on: false, gains: [0.0; 10], pre: 1.0, rate, coefs: [Coef::default(); 10], st: [[State::default(); 2]; 10] };
        e.recalc();
        e
    }
    pub fn set(&mut self, on: bool, gains: [f32; 10], pre_db: f32) {
        self.on = on;
        self.gains = gains;
        self.pre = 10f32.powf(pre_db / 20.0);
        self.recalc();
    }
    pub fn set_rate(&mut self, rate: f32) {
        self.rate = rate;
        self.recalc();
        self.st = [[State::default(); 2]; 10];
    }
    fn recalc(&mut self) {
        for i in 0..10 {
            let kind = if i == 0 { Kind::LowShelf } else if i == 9 { Kind::HighShelf } else { Kind::Peak };
            self.coefs[i] = coef(kind, EQ_FREQS[i], 1.1, self.gains[i], self.rate);
        }
    }
    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        if !self.on {
            return (l, r);
        }
        let mut s = [l * self.pre, r * self.pre];
        for (b, c) in self.coefs.iter().enumerate() {
            if self.gains[b] == 0.0 {
                continue;
            }
            for ch in 0..2 {
                let st = &mut self.st[b][ch];
                let x = s[ch];
                let y = c.b0 * x + c.b1 * st.x1 + c.b2 * st.x2 - c.a1 * st.y1 - c.a2 * st.y2;
                st.x2 = st.x1;
                st.x1 = x;
                st.y2 = st.y1;
                st.y1 = y;
                s[ch] = y;
            }
        }
        (s[0], s[1])
    }
}

/// ReplayGain: ganho linear a partir das tags, sem deixar estourar (pico). Igual ao app gráfico.
pub fn replay_gain(rg: Option<&ReplayGain>, mode: Rg) -> f32 {
    let Some(rg) = rg else { return 1.0 };
    let (db, peak) = match mode {
        Rg::Desligado => return 1.0,
        Rg::Album => (rg.album.or(rg.track), rg.album_peak.or(rg.track_peak)),
        Rg::Musica => (rg.track.or(rg.album), rg.track_peak.or(rg.album_peak)),
    };
    let Some(db) = db else { return 1.0 };
    let mut g = 10f32.powf(db / 20.0);
    if let Some(p) = peak {
        if p > 0.0 && g * p > 1.0 {
            g = 1.0 / p;
        }
    }
    g.min(4.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaygain() {
        let rg = ReplayGain { track: Some(-6.0), album: Some(-3.0), track_peak: Some(0.9), album_peak: Some(0.95) };
        assert!((replay_gain(Some(&rg), Rg::Musica) - 0.501).abs() < 0.01);
        assert!((replay_gain(Some(&rg), Rg::Album) - 0.708).abs() < 0.01);
        assert_eq!(replay_gain(Some(&rg), Rg::Desligado), 1.0);
        assert_eq!(replay_gain(None, Rg::Musica), 1.0);
        // ganho positivo limitado pelo pico
        let alto = ReplayGain { track: Some(6.0), album: None, track_peak: Some(0.8), album_peak: None };
        assert!((replay_gain(Some(&alto), Rg::Musica) - 1.25).abs() < 0.001);
        // sem a tag de álbum, usa a da música
        assert!((replay_gain(Some(&alto), Rg::Album) - 1.25).abs() < 0.001);
        // nunca passa de 4x
        let enorme = ReplayGain { track: Some(20.0), ..Default::default() };
        assert_eq!(replay_gain(Some(&enorme), Rg::Musica), 4.0);
    }

    #[test]
    fn equalizador_normal_nao_muda_o_som() {
        let mut e = Equalizer::new(44100.0);
        e.set(true, [0.0; 10], 0.0);
        assert_eq!(e.process(0.3, -0.2), (0.3, -0.2));
    }

    #[test]
    fn grave_forte_aumenta_o_grave() {
        let mut e = Equalizer::new(44100.0);
        e.set(true, PRESETS[1].1, 0.0);
        let mut peak = 0f32;
        for n in 0..44100 {
            let x = (2.0 * std::f32::consts::PI * 40.0 * n as f32 / 44100.0).sin() * 0.25;
            let (y, _) = e.process(x, x);
            if n > 4000 {
                peak = peak.max(y.abs());
            }
        }
        assert!(peak > 0.25 * 1.6, "pico {peak}");
    }
}
