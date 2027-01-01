// Configuração (~/.config/sidera-musica-tui/config.toml). Tudo aqui tem controle em F9.
use crate::keys::Action;
use crate::util;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "kebab-case")]
pub enum Source {
    Pasta { id: String, nome: String, caminho: PathBuf },
    Rede {
        id: String,
        nome: String,
        /// "smb" ou "ssh"
        protocolo: String,
        endereco: String,
        #[serde(default)]
        pasta: String,
        #[serde(default)]
        usuario: String,
        #[serde(default)]
        dominio: String,
    },
}

impl Source {
    pub fn id(&self) -> &str {
        match self {
            Source::Pasta { id, .. } | Source::Rede { id, .. } => id,
        }
    }
    pub fn nome(&self) -> &str {
        match self {
            Source::Pasta { nome, .. } | Source::Rede { nome, .. } => nome,
        }
    }
    pub fn set_nome(&mut self, n: String) {
        match self {
            Source::Pasta { nome, .. } | Source::Rede { nome, .. } => *nome = n,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum CorModo {
    Sidera,
    Propria,
    Capa,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Visual {
    Barras,
    Ondas,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Capa {
    /// imagem de verdade quando o terminal suporta (Kitty, Sixel, iTerm2)
    Automatica,
    /// sempre em meio-blocos coloridos
    MeioBlocos,
    /// sem imagem (só o desenho de nota)
    Desligada,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Rg {
    Desligado,
    Musica,
    Album,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Repetir {
    Nao,
    Todas,
    Uma,
}

/// Arrumação da tela Tocando agora (Shift+M).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    #[default]
    Classico,
    Centralizado,
    Letra,
    Palco,
    Zen,
}
impl Layout {
    pub const TODOS: [Layout; 5] = [Layout::Classico, Layout::Centralizado, Layout::Letra, Layout::Palco, Layout::Zen];
    pub fn nome(self) -> &'static str {
        match self {
            Layout::Classico => t!("Clássico"),
            Layout::Centralizado => t!("Centralizado"),
            Layout::Letra => t!("Letra"),
            Layout::Palco => t!("Palco"),
            Layout::Zen => t!("Zen"),
        }
    }
    /// O próximo do ciclo (ou o anterior, com −1).
    pub fn passo(self, d: isize) -> Layout {
        let n = Self::TODOS.len() as isize;
        let i = Self::TODOS.iter().position(|l| *l == self).unwrap_or(0) as isize;
        Self::TODOS[(i + d).rem_euclid(n) as usize]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Eq {
    pub ligado: bool,
    pub predefinicao: String,
    pub ganhos: [f32; 10],
    pub pre: f32,
}
impl Default for Eq {
    fn default() -> Self {
        Eq { ligado: false, predefinicao: n!("Normal").into(), ganhos: [0.0; 10], pre: 0.0 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub primeira_abertura_feita: bool,
    pub fontes: Vec<Source>,
    pub cor: CorModo,
    pub cor_propria: String,
    pub visualizador: Visual,
    pub visualizador_ligado: bool,
    /// mostra a letra em Tocando agora, no lugar de "A seguir"
    pub letra: bool,
    pub capa: Capa,
    /// layout de Tocando agora ao abrir (quando não é para lembrar o último)
    pub layout_padrao: Layout,
    pub layout_lembrar: bool,
    /// o último usado
    pub layout_ultimo: Option<Layout>,
    /// painel Fila / Playlists aberto no layout Centralizado
    pub painel_fila: bool,
    /// 0 = sem pausa; 1 a 12 = crossfade em segundos
    pub crossfade: u8,
    pub replaygain: Rg,
    pub velocidade: f32,
    /// nome do dispositivo de saída ("" = padrão do sistema)
    pub saida: String,
    pub volume: f32,
    pub aleatorio: bool,
    pub repetir: Repetir,
    pub eq: Eq,
    pub eq_salvas: BTreeMap<String, [f32; 10]>,
    /// função = teclas (a primeira é a principal)
    #[serde(deserialize_with = "ler_teclas")]
    pub teclas: BTreeMap<Action, Vec<String>>,
    /// Escolha da tela de compatibilidade ("continuar") e para qual conjunto de faltas ela vale.
    pub compat_lembrar: String,
    /// "sidera" (a do app Sidera), "pt" ou um dos dicionários de `idiomas/`
    pub idioma: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            primeira_abertura_feita: false,
            fontes: vec![],
            cor: CorModo::Sidera,
            cor_propria: "#5B8CFF".into(),
            visualizador: Visual::Barras,
            visualizador_ligado: true,
            letra: false,
            capa: Capa::Automatica,
            layout_padrao: Layout::Classico,
            layout_lembrar: true,
            layout_ultimo: None,
            painel_fila: true,
            crossfade: 0,
            replaygain: Rg::Desligado,
            velocidade: 1.0,
            saida: String::new(),
            volume: 0.8,
            aleatorio: false,
            repetir: Repetir::Nao,
            eq: Eq::default(),
            eq_salvas: BTreeMap::new(),
            teclas: BTreeMap::new(),
            compat_lembrar: String::new(),
            idioma: "sidera".into(),
        }
    }
}

/// Lê o mapa de teclas pulando funções que não existem (de outra versão), para não perder o resto
/// da configuração por causa delas.
fn ler_teclas<'de, D: serde::Deserializer<'de>>(d: D) -> Result<BTreeMap<Action, Vec<String>>, D::Error> {
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, StrDeserializer};
    let m = BTreeMap::<String, Vec<String>>::deserialize(d)?;
    Ok(m.into_iter()
        .filter_map(|(k, v)| {
            let de: StrDeserializer<Error> = k.as_str().into_deserializer();
            Action::deserialize(de).ok().map(|a| (a, v))
        })
        .collect())
}

pub fn path() -> PathBuf {
    util::config_dir().join("config.toml")
}

impl Config {
    /// O layout com que Tocando agora abre.
    pub fn layout_inicial(&self) -> Layout {
        self.layout_ultimo.filter(|_| self.layout_lembrar).unwrap_or(self.layout_padrao)
    }
    /// Só a língua, para as mensagens de antes de o app abrir (e sem mexer no arquivo).
    pub fn idioma_salvo() -> String {
        std::fs::read_to_string(path()).ok().and_then(|s| s.parse::<toml::Table>().ok()).and_then(|t| t.get("idioma")?.as_str().map(String::from)).unwrap_or_default()
    }
    pub fn load() -> Config {
        let p = path();
        let mut c: Config = match std::fs::read_to_string(&p).map(|s| toml::from_str(&s)) {
            Ok(Ok(c)) => c,
            // arquivo com erro (editado à mão): guarda uma cópia antes de voltar aos padrões
            Ok(Err(_)) => {
                let _ = std::fs::copy(&p, p.with_extension("toml.com-erro"));
                Config::default()
            }
            Err(_) => Config::default(),
        };
        // fontes repetidas nunca ficam
        let mut seen = std::collections::HashSet::new();
        c.fontes.retain(|s| seen.insert(s.id().to_string()));
        c.velocidade = c.velocidade.clamp(0.5, 2.0);
        c.volume = c.volume.clamp(0.0, 1.0);
        c.crossfade = c.crossfade.min(12);
        c
    }
    pub fn save(&self) {
        if let Ok(s) = toml::to_string_pretty(self) {
            let txt = format!(
                "# Sidera Música TUI: tudo aqui pode ser ajustado pela tela F9 (Configurações).\n\n{s}"
            );
            let _ = util::write_atomic(&path(), txt.as_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_ida_e_volta() {
        let mut c = Config::default();
        c.fontes.push(Source::Pasta { id: "dir:1".into(), nome: "Músicas".into(), caminho: "/m".into() });
        c.fontes.push(Source::Rede {
            id: "net:1".into(),
            nome: "PC da sala".into(),
            protocolo: "smb".into(),
            endereco: "192.168.0.2".into(),
            pasta: "musicas".into(),
            usuario: "edu".into(),
            dominio: String::new(),
        });
        c.teclas.insert(Action::Proxima, vec!["ctrl+n".into()]);
        let s = toml::to_string_pretty(&c).unwrap();
        assert!(!s.contains("senha"));
        let d: Config = toml::from_str(&s).unwrap();
        assert_eq!(d.fontes, c.fontes);
        assert_eq!(d.teclas.get(&Action::Proxima).unwrap()[0], "ctrl+n");
    }
    #[test]
    fn funcao_desconhecida_nao_perde_a_configuracao() {
        // "buscar" existia na 1.0.0
        let d: Config = toml::from_str("volume = 0.3\n[teclas]\nbuscar = [\"/\"]\nmudo = [\"n\"]\n").unwrap();
        assert_eq!(d.volume, 0.3);
        assert_eq!(d.teclas.len(), 1);
        assert_eq!(d.teclas[&Action::Mudo], vec!["n".to_string()]);
        assert!(d.visualizador_ligado);
    }
    #[test]
    fn lembra_o_ultimo_layout() {
        // arquivo de uma versão sem layouts: abre no Clássico e lembra por padrão
        let c: Config = toml::from_str("volume = 0.3\n").unwrap();
        assert!(c.layout_lembrar);
        assert_eq!(c.layout_inicial(), Layout::Classico);
        let mut c = Config { layout_padrao: Layout::Palco, ..Default::default() };
        assert_eq!(c.layout_inicial(), Layout::Palco); // ainda não usou nenhum
        c.layout_ultimo = Some(Layout::Zen);
        let mut d: Config = toml::from_str(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(d.layout_inicial(), Layout::Zen);
        d.layout_lembrar = false;
        assert_eq!(d.layout_inicial(), Layout::Palco);
    }
    #[test]
    fn mapa_inteiro_vai_e_volta() {
        let c = Config { teclas: crate::keys::KeyMap::new(&BTreeMap::new()).bindings, ..Default::default() };
        let d: Config = toml::from_str(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(d.teclas, c.teclas);
    }
}
