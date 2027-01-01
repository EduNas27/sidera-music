// Letras das músicas. Mesma ordem de procura e mesma leitura de .lrc do app gráfico
// (sidera-musica: readLyrics em main.js e parseLyrics em renderer/app.js).
use crate::util;
use lofty::file::TaggedFileExt;
use lofty::tag::ItemKey;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origem {
    /// escolhida no app (cópia em ~/.local/share/sidera-musica-tui/letras/)
    App,
    /// .lrc ou .txt com o nome da música, na mesma pasta
    Arquivo,
    /// dentro do arquivo de música
    Embutida,
}
impl Origem {
    pub fn nome(self) -> &'static str {
        match self {
            Origem::App => t!("escolhida no app"),
            Origem::Arquivo => t!("arquivo ao lado da música"),
            Origem::Embutida => t!("embutida na música"),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Letra {
    pub sincronizada: bool,
    /// tempo em segundos (só nas sincronizadas) e texto
    pub linhas: Vec<(Option<f64>, String)>,
}

impl Letra {
    /// A linha que está sendo cantada. O 0,15 s é o mesmo adiantamento do app gráfico.
    pub fn atual(&self, pos: f64) -> Option<usize> {
        if !self.sincronizada {
            return None;
        }
        self.linhas.iter().rposition(|l| l.0.map(|t| t <= pos + 0.15).unwrap_or(false))
    }
}

pub fn pasta() -> PathBuf {
    util::data_dir().join("letras")
}
/// Onde fica a letra escolhida no app para uma música.
pub fn escolhida(track: &Path) -> PathBuf {
    pasta().join(format!("{}.lrc", util::short_hash(&track.to_string_lossy())))
}

/// Uma marca "mm:ss", "mm:ss.xx" ou "mm:ss:xx" → segundos.
fn tempo(s: &str) -> Option<f64> {
    let (m, rest) = s.split_once(':')?;
    let digits = |x: &str, max: usize| !x.is_empty() && x.len() <= max && x.bytes().all(|b| b.is_ascii_digit());
    if !digits(m, 3) {
        return None;
    }
    let (sec, frac) = match rest.split_once(['.', ':']) {
        Some((a, b)) => (a, Some(b)),
        None => (rest, None),
    };
    if !digits(sec, 2) || !frac.map(|f| digits(f, 3)).unwrap_or(true) {
        return None;
    }
    let sec: f64 = format!("{sec}.{}", frac.unwrap_or("0")).parse().ok()?;
    Some(m.parse::<f64>().ok()? * 60.0 + sec)
}

/// Tira as marcas [..] e <mm:ss.xx> (palavra a palavra); devolve os tempos e o texto que sobra.
fn separa(raw: &str) -> (Vec<f64>, String) {
    let mut tempos = vec![];
    let mut texto = String::new();
    let mut resto = raw;
    while let Some(c) = resto.chars().next() {
        let fecha = match c {
            '[' => ']',
            '<' => '>',
            _ => {
                texto.push(c);
                resto = &resto[c.len_utf8()..];
                continue;
            }
        };
        match resto.find(fecha) {
            Some(i) if c == '[' => {
                tempos.extend(tempo(&resto[1..i]));
                resto = &resto[i + 1..];
            }
            Some(i) if tempo(&resto[1..i]).is_some() => resto = &resto[i + 1..],
            _ => {
                texto.push(c);
                resto = &resto[1..];
            }
        }
    }
    (tempos, texto.trim().to_string())
}

/// "[ar:Fulano]", "[offset:+500]"…: nome e valor de uma linha que é só um campo do .lrc.
fn campo(raw: &str) -> Option<(String, &str)> {
    let (k, v) = raw.trim().strip_prefix('[')?.strip_suffix(']')?.split_once(':')?;
    (!k.is_empty() && k.bytes().all(|b| b.is_ascii_alphabetic())).then(|| (k.to_ascii_lowercase(), v))
}

pub fn parse(text: &str) -> Letra {
    let text = text.trim_start_matches('\u{feff}').replace('\r', "");
    let offset = text
        .lines()
        .filter_map(campo)
        .find(|(k, _)| k == "offset")
        .and_then(|(_, v)| v.trim().parse::<f64>().ok())
        .unwrap_or(0.0)
        / 1000.0;
    let mut com_tempo: Vec<(Option<f64>, String)> = vec![];
    let mut sem_tempo: Vec<(Option<f64>, String)> = vec![];
    for raw in text.split('\n') {
        let (tempos, texto) = separa(raw);
        if !tempos.is_empty() {
            com_tempo.extend(tempos.into_iter().map(|t| (Some((t - offset).max(0.0)), texto.clone())));
        } else if campo(raw).is_none() {
            sem_tempo.push((None, texto));
        }
    }
    if !com_tempo.is_empty() {
        com_tempo.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        return Letra { sincronizada: true, linhas: com_tempo };
    }
    let ini = sem_tempo.iter().position(|l| !l.1.is_empty()).unwrap_or(sem_tempo.len());
    let mut linhas = sem_tempo.split_off(ini);
    while linhas.last().map(|l| l.1.is_empty()).unwrap_or(false) {
        linhas.pop();
    }
    Letra { sincronizada: false, linhas }
}

/// Lê um arquivo de texto pequeno; aceita também os antigos em Latin-1.
fn texto(p: &Path) -> Option<String> {
    let m = p.metadata().ok()?;
    if !m.is_file() || m.len() > 2_000_000 {
        return None;
    }
    let b = std::fs::read(p).ok()?;
    let s = String::from_utf8(b).unwrap_or_else(|e| e.into_bytes().iter().map(|&c| c as char).collect());
    (!s.trim().is_empty()).then_some(s)
}

fn embutida(track: &Path) -> Option<String> {
    let f = lofty::read_from_path(track).ok()?;
    f.tags()
        .iter()
        .flat_map(|t| [ItemKey::Lyrics, ItemKey::UnsyncLyrics].into_iter().filter_map(|k| t.get_string(k)))
        .find(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
}

/// 1) escolhida no app  2) .lrc/.txt ao lado da música  3) embutida no arquivo.
pub fn read(track: &Path) -> Option<(Letra, Origem)> {
    let mut cand = vec![(escolhida(track), Origem::App)];
    cand.extend(["lrc", "LRC", "txt"].map(|e| (track.with_extension(e), Origem::Arquivo)));
    cand.into_iter()
        .find_map(|(p, o)| texto(&p).map(|t| (t, o)))
        .or_else(|| embutida(track).map(|t| (t, Origem::Embutida)))
        .map(|(t, o)| (parse(&t), o))
        .filter(|(l, _)| !l.linhas.is_empty())
}

/// Guarda uma cópia do arquivo escolhido.
pub fn choose(track: &Path, file: &Path) -> Result<(), String> {
    let t = texto(file).ok_or(t!("o arquivo não é uma letra em texto (.lrc ou .txt)"))?;
    util::write_atomic(&escolhida(track), t.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varias_marcas_na_mesma_linha() {
        let l = parse("[ar:Alguém]\n[00:12.50][01:02.5]Refrão\n[00:05.00]Começo\n[00:20:25]Outro jeito\n");
        assert!(l.sincronizada);
        let v: Vec<(f64, &str)> = l.linhas.iter().map(|x| (x.0.unwrap(), x.1.as_str())).collect();
        assert_eq!(v, vec![(5.0, "Começo"), (12.5, "Refrão"), (20.25, "Outro jeito"), (62.5, "Refrão")]);
    }

    #[test]
    fn offset_adianta_e_nunca_fica_negativo() {
        let l = parse("[offset:+500]\n[00:00.20]a\n[00:10.00]b\n");
        assert_eq!(l.linhas[0].0, Some(0.0));
        assert_eq!(l.linhas[1].0, Some(9.5));
        let l = parse("[offset: -1000]\n[00:10.00]b");
        assert_eq!(l.linhas[0].0, Some(11.0));
    }

    #[test]
    fn linha_atual() {
        let l = parse("[00:05.00]a\n[00:10.00]b\n[00:15.00]c");
        assert_eq!(l.atual(1.0), None);
        assert_eq!(l.atual(5.0), Some(0));
        assert_eq!(l.atual(9.9), Some(1)); // 0,15 s antes
        assert_eq!(l.atual(99.0), Some(2));
    }

    #[test]
    fn sem_tempo_e_marcas_por_palavra() {
        let l = parse("\n\n[ti:Título]\nPrimeira\n\nSegunda [x2]\n\n");
        assert!(!l.sincronizada);
        let v: Vec<&str> = l.linhas.iter().map(|x| x.1.as_str()).collect();
        assert_eq!(v, vec!["Primeira", "", "Segunda"]);
        assert_eq!(l.atual(10.0), None);
        let l = parse("[00:01.00]<00:01.00>Oi <00:01.50>mundo <3");
        assert_eq!(l.linhas[0].1, "Oi mundo <3");
    }

    #[test]
    fn arquivo_ao_lado_da_musica() {
        let d = std::env::temp_dir().join(format!("sidera-letra-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let m = d.join("Música 1.mp3");
        std::fs::write(d.join("Música 1.txt"), "só texto").unwrap();
        assert_eq!(read(&m).unwrap().1, Origem::Arquivo);
        assert!(!read(&m).unwrap().0.sincronizada);
        // o .lrc vem antes do .txt; arquivo antigo em Latin-1 também abre
        std::fs::write(d.join("Música 1.lrc"), b"[00:01.00]cora\xe7\xe3o").unwrap();
        assert_eq!(read(&m).unwrap().0.linhas[0].1, "coração");
        assert!(read(&d.join("outra.mp3")).is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
