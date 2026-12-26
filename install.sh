#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ "$(id -u)" = 0 ]; then
    echo "Install from your normal account without sudo." >&2
    exit 1
fi
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
if [ -f Cargo.toml ]; then
    cargo build --release --offline --features desktop
    src=target/release
else
    src=.
fi
case "$bin" in
    *'%'*|*'"'*|*'$'*|*'\'*|*'`'*|*'
'*) echo 'Unsupported characters in home path' >&2; exit 1;;
esac
mkdir -p "$bin" "$apps"
for name in roopantar-desktop roopantar; do
    install -m 755 "$src/$name" "$bin/$name"
done
cat > "$apps/io.roopantar.Desktop.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=Roopantar
GenericName=Desktop customization
Comment=Adjust appearance, panel, files and sign-in preferences
Exec="$bin/roopantar-desktop"
Icon=preferences-desktop
Terminal=false
Categories=Settings;DesktopSettings;
Keywords=Dock;Panel;Theme;Files;Login;Wallpaper;
Actions=Shortcuts;Browser;

[Desktop Action Shortcuts]
Name=Open shortcut bar
Exec="$bin/roopantar-desktop" --bar

[Desktop Action Browser]
Name=Browse files
Exec="$bin/roopantar-desktop" --browse
ENTRY
echo 'Installed Roopantar for this account. Open Roopantar from your app menu.'
