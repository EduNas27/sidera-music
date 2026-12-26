#!/bin/bash
# Depois de remover o Sidera Música (RPM/DEB).
# Numa atualização o RPM roda isto com $1 = 1 (e o DEB com "upgrade"): aí não se apaga nada.
case "$1" in
    0|remove|purge) ;;
    *) exit 0 ;;
esac

if type update-alternatives >/dev/null 2>&1; then
    update-alternatives --remove '${executable}' '/opt/${sanitizedProductName}/${executable}' || true
fi
rm -f '/usr/bin/${executable}'

# Sidera Música TUI: só remove o link se ele apontar para a cópia deste pacote,
# e o atalho só se for o nosso (o pacote sidera-musica-tui pode ter os dele).
TUI='/opt/${sanitizedProductName}/resources/sidera-musica-tui'
if [ -L /usr/bin/sidera-musica-tui ] && [ "$(readlink /usr/bin/sidera-musica-tui)" = "$TUI" ]; then
    rm -f /usr/bin/sidera-musica-tui
fi
if [ -f /usr/share/applications/sidera-musica-tui.desktop ] && grep -q '^Icon=sidera-musica$' /usr/share/applications/sidera-musica-tui.desktop; then
    rm -f /usr/share/applications/sidera-musica-tui.desktop
fi
if hash update-desktop-database 2>/dev/null; then
    update-desktop-database /usr/share/applications || true
fi
