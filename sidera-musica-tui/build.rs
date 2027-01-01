// Junta os dicionários de `idiomas/` no programa: uma língua nova é só mais um JSON na pasta.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=idiomas");
    let pasta = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("idiomas");
    let mut v: Vec<_> = fs::read_dir(&pasta).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    v.sort();
    let linhas: String = v.iter().map(|p| format!("    ({:?}, include_str!({:?})),\n", p.file_stem().unwrap().to_string_lossy(), p)).collect();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("idiomas.rs"), format!("pub const IDIOMAS: &[(&str, &str)] = &[\n{linhas}];\n")).unwrap();
}
