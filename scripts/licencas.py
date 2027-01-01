#!/usr/bin/env python3
"""Gera LICENCAS-DE-TERCEIROS.md: tudo o que vai dentro do app (npm) e da versão de terminal (Rust), com licença, autor e texto.
Uso: python3 scripts/licencas.py   (rode depois de mudar uma dependência; precisa do node_modules e do ~/.cargo/registry)"""
import hashlib, json, os, sys, tomllib
from pathlib import Path

R = Path(__file__).resolve().parent.parent
ARQ = ("licen", "copying", "unlicense", "notice", "ofl")
textos, itens = {}, []
LIDAS = {"jsbi": "Apache-2.0", "map-stream": "MIT"}          # não declaram no package.json: conferido no arquivo de licença


def juntar(tipo, nome, versao, licenca, autor, link, pasta):
    usados = []
    for f in sorted(pasta.iterdir()) if pasta.is_dir() else []:
        if f.is_file() and f.name.lower().startswith(ARQ):
            t = "\n".join(l.rstrip() for l in f.read_text(errors="replace").strip().splitlines())
            h = hashlib.sha256(t.encode()).hexdigest()[:10]
            textos.setdefault(h, (t, []))[1].append(f"{nome} {versao}")
            usados.append(h)
    itens.append((tipo, nome, versao, licenca or LIDAS.get(nome) or "não declarada", autor or "veja o projeto", link, usados))


def limpo(u):
    u = (u.get("url", "") if isinstance(u, dict) else u or "").removeprefix("git+").replace("git://", "https://").removesuffix(".git")
    return u if u.startswith("http") else f"https://github.com/{u.removeprefix('github:')}" if u.count("/") == 1 else ""


for k, v in json.loads((R / "package-lock.json").read_text())["packages"].items():
    if not k or v.get("optional") or (v.get("dev") and k not in ("node_modules/electron", "node_modules/@fontsource/outfit")):
        continue
    p = json.loads((R / k / "package.json").read_text())
    l = p.get("license") or p.get("licenses")
    l = " OR ".join(x if isinstance(x, str) else x.get("type", "") for x in l) if isinstance(l, list) else l.get("type") if isinstance(l, dict) else l
    a = p.get("author"); a = a.get("name") if isinstance(a, dict) else a
    juntar("App", p["name"], p["version"], l, (a or "").split(" <")[0].split(" (")[0], limpo(p.get("repository")) or f"https://www.npmjs.com/package/{p['name']}", R / k)

REG = next(Path.home().glob(".cargo/registry/src/*"), None) or sys.exit("sem ~/.cargo/registry: compile a versão de terminal antes")
for c in tomllib.loads((R / "sidera-musica-tui/Cargo.lock").read_text())["package"]:
    if not c.get("source"):
        continue
    d = REG / f"{c['name']}-{c['version']}"
    p = tomllib.loads((d / "Cargo.toml").read_text())["package"]
    juntar("Terminal", c["name"], c["version"], p.get("license"), ", ".join(a.split(" <")[0] for a in p.get("authors", [])[:3]),
           p.get("repository") or f"https://crates.io/crates/{c['name']}", d)

s = ["# Licenças de terceiros", "",
     "O código do Sidera Música é MIT. Ele leva junto os projetos abaixo, cada um com a própria licença e sem garantia dos autores.",
     "A lista é gerada por `scripts/licencas.py`. Parte das bibliotecas da versão de terminal só entra em outros sistemas.", "",
     "- **App**: Electron e bibliotecas npm. As licenças do Chromium vão no pacote, em `LICENSES.chromium.html`.",
     "- **Terminal**: bibliotecas Rust, compiladas dentro do `sidera-musica-tui`.",
     "- As bibliotecas LGPL e MPL vão sem modificação. O código-fonte delas está no link de cada uma.",
     "- Fontes Outfit e JetBrains Mono: SIL Open Font License 1.1.", "",
     "| Parte | Projeto | Versão | Licença | Autor | Texto |", "|---|---|---|---|---|---|"]
for t, n, v, l, a, u, h in sorted(itens, key=lambda x: (x[0], x[1].lower(), x[2])):
    s.append(f"| {t} | [{n}]({u}) | {v} | {l} | {a.replace('|', '/')} | {' '.join(f'[{x}](#{x})' for x in h) or 'no link do projeto'} |")
s += ["", "## Textos", ""]
for h, (t, quem) in sorted(textos.items()):
    cerca = "`" * 4 if "```" in t else "```"
    s += [f"### {h}", "", f"Usado por: {', '.join(sorted(set(quem)))}", "", cerca + "text", t, cerca, ""]
(R / "LICENCAS-DE-TERCEIROS.md").write_text("\n".join(s))
print(len(itens), "projetos,", len(textos), "textos;", "sem licença declarada:", [i[1] for i in itens if i[3] == "não declarada"], "sem texto:", sum(not i[6] for i in itens))
