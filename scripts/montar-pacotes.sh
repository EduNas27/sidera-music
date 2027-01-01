#!/usr/bin/env bash
# Compila a versão de terminal, roda os testes e monta RPM e AppImage num contêiner do Fedora 45, sem instalar nada no PC.
# Uso: scripts/montar-pacotes.sh     (precisa de podman, do node_modules e do Rust em ~/.cargo e ~/.rustup)
set -euo pipefail
R="$(cd "$(dirname "$0")/.." && pwd)"; IMG=localhost/sidera-musica-montagem:45
podman image exists "$IMG" || printf '%s\n' 'FROM registry.fedoraproject.org/fedora:45' \
    'RUN dnf -qy install alsa-lib-devel pkgconf-pkg-config gcc rpm-build libxcrypt-compat nodejs npm findutils && dnf clean all' | podman build -q -t "$IMG" -
mkdir -p "$HOME/.cache/electron" "$HOME/.cache/electron-builder"
podman run --rm -i --userns=keep-id --security-opt label=disable -e HOME="$HOME" -e USER=montagem -w "$R" -v "$R:$R" -v "$HOME/.cargo:$HOME/.cargo" \
    -v "$HOME/.rustup:$HOME/.rustup:ro" -v "$HOME/.cache/electron:$HOME/.cache/electron" -v "$HOME/.cache/electron-builder:$HOME/.cache/electron-builder" "$IMG" bash -s <<'E2'
set -euo pipefail
mkdir -p /tmp/calco; cat > /tmp/calco/rpmbuild <<'E3'
#!/bin/bash
# o rpm 4.20+ limpa o BUILD antes do %install, e o fpm do electron-builder ainda conta com ele: guarda e copia
spec="${@: -1}"; top=$(dirname "$(dirname "$spec")")
mv "$top/BUILD" "$top/STAGE"; mkdir "$top/BUILD"
sed -i "s#^%install.*#%install\nmkdir -p %{buildroot}\ncp -a $top/STAGE/. %{buildroot}/#" "$spec"
exec /usr/bin/rpmbuild "$@"
E3
chmod +x /tmp/calco/rpmbuild; export PATH="/tmp/calco:$HOME/.cargo/bin:$PATH"
(cd sidera-musica-tui && cargo build --release --locked && cargo test --release --locked && cargo generate-rpm)
npx electron-builder --linux rpm AppImage
v=$(sed -n 's/^version = "\(.*\)"/\1/p' sidera-musica-tui/Cargo.toml | head -1); cp "sidera-musica-tui/target/generate-rpm/sidera-musica-tui-$v-1.x86_64.rpm" dist/
E2
a=$(node -p "require('$R/package.json').version"); t=$(sed -n 's/^version = "\(.*\)"/\1/p' "$R/sidera-musica-tui/Cargo.toml" | head -1)
cd "$R/dist"; sha256sum "Sidera-Musica-$a-x86_64.AppImage" "Sidera-Musica-$a-x86_64.rpm" "sidera-musica-tui-$t-1.x86_64.rpm" > SHA256SUMS; ls -lh "Sidera-Musica-$a"* "sidera-musica-tui-$t"*
