#!/bin/bash
# Depois de instalar o Sidera Música (RPM/DEB).
# 1) O mesmo que o electron-builder faz por padrão: link /usr/bin/${executable}.
if type update-alternatives >/dev/null 2>&1; then
    if [ -L '/usr/bin/${executable}' -a -e '/usr/bin/${executable}' -a "`readlink '/usr/bin/${executable}'`" != '/etc/alternatives/${executable}' ]; then
        rm -f '/usr/bin/${executable}'
    fi
    update-alternatives --install '/usr/bin/${executable}' '${executable}' '/opt/${sanitizedProductName}/${executable}' 100 || ln -sf '/opt/${sanitizedProductName}/${executable}' '/usr/bin/${executable}'
else
    ln -sf '/opt/${sanitizedProductName}/${executable}' '/usr/bin/${executable}'
fi
chmod 4755 '/opt/${sanitizedProductName}/chrome-sandbox' || true

# 2) Sidera Música TUI (versão de terminal), que vem junto em resources/.
TUI='/opt/${sanitizedProductName}/resources/sidera-musica-tui'
if [ -x "$TUI" ]; then
    # só cria o link se não houver nada lá, ou se já for um link (nunca apaga um arquivo de verdade,
    # como o do pacote sidera-musica-tui)
    if [ ! -e /usr/bin/sidera-musica-tui ] || [ -L /usr/bin/sidera-musica-tui ]; then
        ln -sf "$TUI" /usr/bin/sidera-musica-tui
    fi
    if [ ! -e /usr/share/applications/sidera-musica-tui.desktop ]; then
        install -m 644 '/opt/${sanitizedProductName}/resources/sidera-musica-tui.desktop' /usr/share/applications/sidera-musica-tui.desktop || true
    fi
fi

if hash update-mime-database 2>/dev/null; then
    update-mime-database /usr/share/mime || true
fi
if hash update-desktop-database 2>/dev/null; then
    update-desktop-database /usr/share/applications || true
fi
