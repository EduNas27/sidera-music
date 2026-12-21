// Troca o executável por um lançador que escolhe Wayland/X11 sozinho
// e desliga o sandbox SUID (que não funciona dentro de AppImage).
const fs = require('fs');
const path = require('path');
exports.default = async (ctx) => {
  if (ctx.electronPlatformName !== 'linux') return;
  const name = ctx.packager.executableName;
  const bin = path.join(ctx.appOutDir, name);
  fs.renameSync(bin, bin + '.bin');
  fs.writeFileSync(bin, `#!/bin/bash
HERE="$(dirname "$(readlink -f "$0")")"
ARGS=(--no-sandbox)
if [ -n "$WAYLAND_DISPLAY" ] || [ "$XDG_SESSION_TYPE" = "wayland" ]; then
  ARGS+=(--ozone-platform-hint=auto --enable-features=WaylandWindowDecorations --enable-wayland-ime)
fi
LOG="\${XDG_CACHE_HOME:-$HOME/.cache}/sidera-musica/ultimo-erro.log"
mkdir -p "$(dirname "$LOG")"
exec "$HERE/${name}.bin" "\${ARGS[@]}" "$@" 2> >(tee "$LOG" >&2)
`, { mode: 0o755 });
};
