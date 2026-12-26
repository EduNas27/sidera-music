// Estatísticas: uma música conta depois de 30 s ou metade dela (o que vier antes).
use crate::util;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Play {
    pub count: u32,
    pub secs: f64,
    pub last: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hist {
    pub k: String,
    pub ts: i64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub plays: BTreeMap<String, Play>,
    /// dia (AAAA-MM-DD) → segundos ouvidos
    pub days: BTreeMap<String, f64>,
    pub history: Vec<Hist>,
    /// artista de cada chave (para o top de artistas, mesmo sem a música na biblioteca)
    #[serde(default)]
    pub artists: BTreeMap<String, String>,
    #[serde(default)]
    pub titles: BTreeMap<String, String>,
}

/// Escuta em andamento.
#[derive(Clone, Debug)]
pub struct Listen {
    pub key: String,
    pub artist: String,
    pub title: String,
    pub dur: f64,
    pub secs: f64,
    /// segundos já somados nas estatísticas
    pub saved: f64,
    /// já contou como "tocada"
    pub counted: bool,
}

pub fn counts(secs: f64, dur: f64) -> bool {
    let dur = if dur > 0.0 { dur } else { 60.0 };
    secs >= 30f64.min(dur * 0.5)
}

impl Stats {
    pub fn load() -> Stats {
        crate::playlists::load_json("estatisticas")
    }
    pub fn save(&self) {
        crate::playlists::save_json("estatisticas", self);
    }
    /// Fecha uma escuta. Devolve true se ela contou como "tocada".
    /// Soma o tempo ouvido desde a última vez e conta a música assim que ela passa do limite.
    /// Chamado durante a música (de tempos em tempos) e no fim dela.
    /// Devolve true se a música contou como "tocada" agora.
    pub fn finish(&mut self, l: &mut Listen, now: i64) -> bool {
        let add = l.secs - l.saved;
        if l.secs < 1.0 || (add <= 0.0 && l.counted) {
            return false;
        }
        l.saved = l.secs;
        let p = self.plays.entry(l.key.clone()).or_default();
        p.secs += add.max(0.0);
        *self.days.entry(util::local_day(now)).or_default() += add.max(0.0);
        self.artists.insert(l.key.clone(), l.artist.clone());
        self.titles.insert(l.key.clone(), l.title.clone());
        if !l.counted && counts(l.secs, l.dur) {
            l.counted = true;
            p.count += 1;
            p.last = now;
            self.history.push(Hist { k: l.key.clone(), ts: now });
            if self.history.len() > 500 {
                let cut = self.history.len() - 500;
                self.history.drain(..cut);
            }
            return true;
        }
        false
    }
    pub fn total_secs(&self) -> f64 {
        self.days.values().sum()
    }
    pub fn total_plays(&self) -> u32 {
        self.plays.values().map(|p| p.count).sum()
    }
    pub fn distinct(&self) -> usize {
        self.plays.values().filter(|p| p.count > 0).count()
    }
    /// Os últimos 14 dias, do mais antigo para hoje: (rótulo "dd/mm", segundos).
    pub fn last_days(&self, now: i64) -> Vec<(String, f64)> {
        (0..14)
            .rev()
            .map(|i| {
                let d = util::local_day(now - i * 86400);
                let v = self.days.get(&d).copied().unwrap_or(0.0);
                (format!("{}/{}", &d[8..10], &d[5..7]), v)
            })
            .collect()
    }
    pub fn top_tracks(&self, n: usize) -> Vec<(String, u32)> {
        let mut v: Vec<(String, u32)> = self.plays.iter().filter(|(_, p)| p.count > 0).map(|(k, p)| (k.clone(), p.count)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
    pub fn top_artists(&self, n: usize) -> Vec<(String, u32)> {
        let mut m: BTreeMap<String, (String, u32)> = BTreeMap::new();
        for (k, p) in &self.plays {
            if p.count == 0 {
                continue;
            }
            let name = self.artists.get(k).cloned().unwrap_or_else(|| k.split('|').next().unwrap_or("").to_string());
            let e = m.entry(util::norm(&name)).or_insert((name, 0));
            e.1 += p.count;
        }
        let mut v: Vec<(String, u32)> = m.into_values().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn l(secs: f64, dur: f64) -> Listen {
        Listen { key: "a|b|c".into(), artist: "A".into(), title: "B".into(), dur, secs, saved: 0.0, counted: false }
    }
    #[test]
    fn regra_dos_30_segundos_ou_metade() {
        assert!(counts(30.0, 240.0));
        assert!(!counts(29.0, 240.0));
        // música curta: metade basta
        assert!(counts(20.0, 40.0));
        assert!(!counts(19.0, 40.0));
        // duração desconhecida: 30 s
        assert!(counts(30.0, 0.0));
    }
    #[test]
    fn contagem() {
        let mut s = Stats::default();
        let now = 1_766_000_000;
        assert!(!s.finish(&mut l(0.5, 200.0), now)); // nem registra
        assert!(s.plays.is_empty());
        assert!(!s.finish(&mut l(10.0, 200.0), now)); // soma tempo, não conta
        assert_eq!(s.total_plays(), 0);
        assert_eq!(s.total_secs(), 10.0);
        assert!(s.finish(&mut l(45.0, 200.0), now));
        assert!(s.finish(&mut l(200.0, 200.0), now));
        assert_eq!(s.total_plays(), 2);
        assert_eq!(s.distinct(), 1);
        assert_eq!(s.total_secs(), 255.0);
        assert_eq!(s.history.len(), 2);
        assert_eq!(s.top_artists(5), vec![("A".to_string(), 2)]);
        let days = s.last_days(now);
        assert_eq!(days.len(), 14);
        assert_eq!(days[13].1, 255.0);
    }
    #[test]
    fn escuta_em_partes_conta_uma_vez() {
        let mut s = Stats::default();
        let now = 1_766_000_000;
        let mut e = l(0.0, 200.0);
        e.secs = 15.0;
        assert!(!s.finish(&mut e, now)); // guarda 15 s, ainda não conta
        e.secs = 31.0;
        assert!(s.finish(&mut e, now)); // passou de 30 s: conta agora
        e.secs = 120.0;
        assert!(!s.finish(&mut e, now)); // só soma o tempo
        assert!(!s.finish(&mut e, now)); // nada novo
        assert_eq!(s.total_plays(), 1);
        assert_eq!(s.total_secs(), 120.0);
        assert_eq!(s.history.len(), 1);
    }
}
