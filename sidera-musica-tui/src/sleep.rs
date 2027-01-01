// Timer para dormir: para a música depois de um tempo ou no fim da música atual, baixando o volume
// aos poucos no último minuto.
use std::time::{Duration, Instant};

pub const OPCOES: [(&str, Option<u64>); 6] =
    [(n!("15 minutos"), Some(15)), (n!("30 minutos"), Some(30)), (n!("45 minutos"), Some(45)), (n!("60 minutos"), Some(60)), (n!("90 minutos"), Some(90)), (n!("No fim desta música"), None)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dormir {
    Ate(Instant),
    FimDaMusica,
}

impl Dormir {
    pub fn novo(minutos: Option<u64>, agora: Instant) -> Dormir {
        match minutos {
            Some(m) => Dormir::Ate(agora + Duration::from_secs(m * 60)),
            None => Dormir::FimDaMusica,
        }
    }
    /// Quanto falta, em segundos. `resto` é o que falta da música (no tempo do relógio).
    pub fn falta(&self, agora: Instant, resto: f64) -> f64 {
        match self {
            Dormir::Ate(t) => t.saturating_duration_since(agora).as_secs_f64(),
            Dormir::FimDaMusica => resto.max(0.0),
        }
    }
    /// Acabou o tempo? (no fim da música quem avisa é o tocador)
    pub fn acabou(&self, agora: Instant) -> bool {
        matches!(self, Dormir::Ate(t) if agora >= *t)
    }
}

/// Quanto do volume fica: 1 até o último minuto, depois desce até 0.
pub fn volume(falta: f64) -> f32 {
    (falta / 60.0).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conta_o_tempo_e_acaba() {
        let t0 = Instant::now();
        let d = Dormir::novo(Some(15), t0);
        assert_eq!(d.falta(t0, 0.0), 900.0);
        assert!(!d.acabou(t0 + Duration::from_secs(899)));
        assert!(d.acabou(t0 + Duration::from_secs(900)));
        assert_eq!(d.falta(t0 + Duration::from_secs(5000), 0.0), 0.0);
    }

    #[test]
    fn no_fim_da_musica() {
        let t0 = Instant::now();
        let d = Dormir::novo(None, t0);
        assert_eq!(d.falta(t0, 42.0), 42.0);
        assert!(!d.acabou(t0 + Duration::from_secs(99999)));
    }

    #[test]
    fn volume_desce_no_ultimo_minuto() {
        assert_eq!(volume(900.0), 1.0);
        assert_eq!(volume(60.0), 1.0);
        assert_eq!(volume(30.0), 0.5);
        assert_eq!(volume(0.0), 0.0);
    }
}
