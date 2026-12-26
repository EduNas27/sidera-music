// Visualizador: FFT (rustfft) das amostras que acabaram de sair pela caixa de som.
use rustfft::{FftPlanner, num_complex::Complex};
use std::sync::Arc;

const N: usize = 2048;

pub struct Viz {
    fft: Arc<dyn rustfft::Fft<f32>>,
    window: Vec<f32>,
    buf: Vec<Complex<f32>>,
    /// alturas suavizadas (0..1) por barra
    pub bars: Vec<f32>,
    /// forma de onda para o modo ondas: (mínimo, máximo) de cada trecho, em −1..1
    pub wave: Vec<(f32, f32)>,
    /// ganho automático da onda (para ela ocupar a altura mesmo em músicas baixas)
    gain: f32,
}

impl Viz {
    pub fn new() -> Viz {
        let fft = FftPlanner::new().plan_fft_forward(N);
        let window = (0..N).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (N - 1) as f32).cos()).collect();
        Viz { fft, window, buf: vec![Complex::default(); N], bars: vec![], wave: vec![], gain: 2.0 }
    }

    /// `samples`: as últimas amostras (mono). `n`: número de barras. `rate`: taxa da saída.
    pub fn update(&mut self, samples: &[f32], n: usize, rate: f32, playing: bool) {
        if self.bars.len() != n {
            self.bars = vec![0.0; n];
        }
        if !playing || samples.len() < N {
            for b in self.bars.iter_mut() {
                *b *= 0.82;
            }
            for w in self.wave.iter_mut() {
                *w = (w.0 * 0.8, w.1 * 0.8);
            }
            return;
        }
        let s = &samples[samples.len() - N..];
        for i in 0..N {
            self.buf[i] = Complex::new(s[i] * self.window[i], 0.0);
        }
        self.fft.process(&mut self.buf);
        let (lo, hi) = (40f32, 16000f32.min(rate * 0.48));
        let bin_hz = rate / N as f32;
        for b in 0..n {
            let f0 = lo * (hi / lo).powf(b as f32 / n as f32);
            let f1 = lo * (hi / lo).powf((b + 1) as f32 / n as f32);
            let i0 = ((f0 / bin_hz) as usize).max(1);
            let i1 = ((f1 / bin_hz) as usize).max(i0 + 1).min(N / 2);
            let mut m = 0f32;
            for i in i0..i1 {
                m = m.max(self.buf[i].norm());
            }
            // dB, com um leve reforço nos agudos (que têm menos energia)
            let db = 20.0 * (m / (N as f32 * 0.25) + 1e-9).log10() + 3.0 * (b as f32 / n as f32) * 4.0;
            let v = ((db + 62.0) / 58.0).clamp(0.0, 1.0);
            let cur = self.bars[b];
            self.bars[b] = if v > cur { cur + (v - cur) * 0.65 } else { cur - (cur - v) * 0.22 };
        }
        // forma de onda: 4 pontos por coluna, amostrados nas últimas 1024 amostras
        let w = n * 2;
        let tail = &samples[samples.len() - 1024..];
        let peak = tail.iter().fold(0f32, |m, v| m.max(v.abs()));
        let target = (0.9 / peak.max(0.03)).min(12.0);
        // sobe devagar e desce rápido, para não estourar nos picos
        self.gain += (target - self.gain) * if target < self.gain { 0.5 } else { 0.06 };
        let g = self.gain;
        self.wave = (0..w)
            .map(|i| {
                // mínimo e máximo de cada trecho: desenha a onda inteira, sem perder os agudos
                let a = i * tail.len() / w;
                let b = ((i + 1) * tail.len() / w).max(a + 1).min(tail.len());
                let (lo, hi) = tail[a..b].iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
                ((lo * g).clamp(-1.0, 1.0), (hi * g).clamp(-1.0, 1.0))
            })
            .collect();
    }
}
