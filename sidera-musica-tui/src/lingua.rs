// Outras línguas. O texto em português é a chave do dicionário (`idiomas/<língua>.json`, dentro do programa);
// o que não tiver tradução aparece em português.
//   t!("texto")              traduz um texto fixo
//   tf!("{} na fila", n)     o mesmo que format!, com o molde traduzido ("{0}" e "{1}" mudam a ordem)
//   n!("texto")              só marca: o texto também é usado como nome interno; quem mostra chama `lingua::t`
// Nomes de músicas, artistas, álbuns e playlists nunca passam por aqui.
use std::collections::HashMap;
use std::sync::OnceLock;
#[cfg(not(test))]
use std::sync::atomic::{AtomicUsize, Ordering};

include!(concat!(env!("OUT_DIR"), "/idiomas.rs"));

#[macro_export]
macro_rules! t {
    ($s:literal) => {
        $crate::lingua::t($s)
    };
}
#[macro_export]
macro_rules! n {
    ($s:literal) => {
        $s
    };
}
#[macro_export]
macro_rules! tf {
    ($s:literal $(, $a:expr)* $(,)?) => {
        $crate::lingua::molde($crate::lingua::t($s), &[$(($a).to_string()),*])
    };
}

/// Como a biblioteca guarda uma música sem artista (igual em todas as línguas, para favoritas e playlists baterem).
pub const SEM_ARTISTA: &str = n!("Artista desconhecido");

/// 0 = português; n = IDIOMAS[n - 1]. Nos testes, cada um tem a sua.
#[cfg(not(test))]
static ATUAL: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
fn atual() -> usize {
    ATUAL.load(Ordering::Relaxed)
}
#[cfg(not(test))]
fn trocar(i: usize) {
    ATUAL.store(i, Ordering::Relaxed);
}
#[cfg(test)]
thread_local!(static ATUAL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
#[cfg(test)]
fn atual() -> usize {
    ATUAL.get()
}
#[cfg(test)]
fn trocar(i: usize) {
    ATUAL.set(i);
}

fn dicionario(i: usize) -> &'static HashMap<String, String> {
    static D: OnceLock<Vec<OnceLock<HashMap<String, String>>>> = OnceLock::new();
    D.get_or_init(|| IDIOMAS.iter().map(|_| OnceLock::new()).collect())[i].get_or_init(|| serde_json::from_str(IDIOMAS[i].1).unwrap_or_default())
}

/// A tradução de um texto, ou ele mesmo.
pub fn t(s: &str) -> &str {
    match atual() {
        0 => s,
        i => dicionario(i - 1).get(s).map(|x| x.as_str()).unwrap_or(s),
    }
}

fn dado(chave: &str, pt: &'static str) -> &'static str {
    match atual() {
        0 => pt,
        i => dicionario(i - 1).get(chave).map(|x| x.as_str()).unwrap_or(pt),
    }
}
/// O separador dos decimais ("1,25") e o dos milhares ("4.219"): `_decimal` e `_milhar` no dicionário.
pub fn decimal() -> &'static str {
    dado("_decimal", ",")
}
pub fn milhar() -> &'static str {
    dado("_milhar", ".")
}

/// O nome do artista para mostrar.
pub fn artista(s: &str) -> &str {
    if s == SEM_ARTISTA { t(s) } else { s }
}

/// Troca "{}" (na ordem) e "{0}", "{1}"… pelos valores.
pub fn molde(m: &str, v: &[String]) -> String {
    let mut out = String::with_capacity(m.len() + 16);
    let (mut resto, mut prox) = (m, 0);
    while let Some(i) = resto.find('{') {
        out.push_str(&resto[..i]);
        let Some(f) = resto[i..].find('}') else { break };
        let dentro = &resto[i + 1..i + f];
        let n = if dentro.is_empty() { prox } else { dentro.parse().unwrap_or(usize::MAX) };
        prox += usize::from(dentro.is_empty());
        match v.get(n) {
            Some(x) => out.push_str(x),
            None => out.push_str(&resto[i..=i + f]),
        }
        resto = &resto[i + f + 1..];
    }
    out + resto
}

/// As línguas que dá para escolher: (código, nome). "sidera" = a mesma do app Sidera.
pub fn opcoes() -> Vec<(String, String)> {
    let mut v = vec![("sidera".to_string(), t!("O mesmo do Sidera").to_string()), ("pt".into(), "Português".into())];
    v.extend((0..IDIOMAS.len()).map(|i| (IDIOMAS[i].0.to_string(), dicionario(i).get("_nome").cloned().unwrap_or_else(|| IDIOMAS[i].0.to_string()))));
    v
}

/// A língua do app Sidera (~/.config/sidera/idioma.conf); "auto" segue a do sistema.
fn do_sidera() -> String {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(Into::into).unwrap_or_else(|| crate::util::home().join(".config"));
    let txt = std::fs::read_to_string(base.join("sidera/idioma.conf")).unwrap_or_default();
    let c = txt.lines().find_map(|l| l.trim().strip_prefix("IDIOMA=")).map(|v| v.trim_matches('"').to_string()).unwrap_or_else(|| "pt".into());
    if c == "auto" { do_sistema() } else { c }
}
fn do_sistema() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_else(|| "pt".into())
}

/// Onde está um código ("es", "es_MX.UTF-8", "zh_CN"): o inteiro primeiro, depois só a língua.
fn indice(cod: &str) -> usize {
    let c = cod.split(['.', '@']).next().unwrap_or("").replace('-', "_");
    let curto = c.split('_').next().unwrap_or("");
    let acha = |x: &str| IDIOMAS.iter().position(|(k, _)| k.eq_ignore_ascii_case(x)).map(|i| i + 1);
    acha(&c).or_else(|| acha(curto)).unwrap_or(0)
}

/// Passa a usar a escolha das configurações ("sidera", "pt", "en"…).
pub fn usar(escolha: &str) {
    let c = if escolha.is_empty() || escolha == "sidera" { do_sidera() } else { escolha.to_string() };
    trocar(indice(&c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn molde_na_ordem_e_trocado() {
        let v = ["a".to_string(), "b".to_string()];
        assert_eq!(molde("{} e {}", &v), "a e b");
        assert_eq!(molde("{1}, {0}", &v), "b, a");
        assert_eq!(molde("sem nada", &v), "sem nada");
    }

    #[test]
    fn nome_de_musica_com_chaves_nao_quebra() {
        assert_eq!(molde("“{}” na fila", &["{1} {}".to_string()]), "“{1} {}” na fila");
    }

    /// Todo texto marcado no código está em todas as línguas, com os mesmos `{}`.
    #[test]
    fn dicionarios_completos() {
        let mut chaves = std::collections::BTreeSet::new();
        fn anda(p: &std::path::Path, out: &mut std::collections::BTreeSet<String>) {
            for e in std::fs::read_dir(p).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    anda(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("lingua.rs") {
                    let s = std::fs::read_to_string(&p).unwrap();
                    for m in ["t!(\"", "tf!(\"", "n!(\""] {
                        for (i, _) in s.match_indices(m) {
                            if i > 0 && (s.as_bytes()[i - 1].is_ascii_alphanumeric() || s.as_bytes()[i - 1] == b'_') {
                                continue;
                            }
                            let r = &s[i + m.len()..];
                            let mut fim = 0;
                            let b = r.as_bytes();
                            while b[fim] != b'"' {
                                fim += if b[fim] == b'\\' { 2 } else { 1 };
                            }
                            out.insert(r[..fim].replace("\\n", "\n").replace("\\\"", "\""));
                        }
                    }
                }
            }
        }
        anda(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut chaves);
        chaves.extend(["O mesmo do Sidera".to_string(), SEM_ARTISTA.to_string()]);
        assert!(chaves.len() > 300);
        if let Ok(p) = std::env::var("SIDERA_CHAVES") {
            std::fs::write(p, serde_json::to_string(&chaves).unwrap()).unwrap();
        }
        let usados = |s: &str, n: usize| (0..n).all(|i| s.contains(&format!("{{{i}}}"))) || s.matches("{}").count() == n;
        let mut ruins = vec![];
        for (i, (c, _)) in IDIOMAS.iter().enumerate() {
            let d = dicionario(i);
            assert!(d.contains_key("_nome"), "{c}: falta _nome");
            for k in &chaves {
                match d.get(k) {
                    None => ruins.push(format!("{c}: falta {k:?}")),
                    Some(v) if !usados(v, k.matches("{}").count()) => ruins.push(format!("{c}: {{}} diferente em {k:?}")),
                    _ => {}
                }
            }
            ruins.extend(d.keys().filter(|k| !k.starts_with('_') && !chaves.contains(*k)).map(|k| format!("{c}: sobra {k:?}")));
        }
        assert!(ruins.is_empty(), "{}", ruins.join("\n"));
    }
}
