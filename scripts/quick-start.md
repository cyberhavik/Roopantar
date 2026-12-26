# Roopantar 0.7.0 Public Beta · Fedora 44 x86-64

Open a terminal in this extracted folder. The GTK app needs an active graphical session and GTK 4. Run as your normal user.

| Command | Action |
| --- | --- |
| `./roopantar-desktop` | Open the settings hub |
| `./roopantar-desktop --bar` | Open the shortcut bar |
| `./roopantar status` | Show system counters |
| `./roopantar search "$HOME/Documents" report` | Find names containing report |
| `./install.sh` | Install both programs and the application launcher for your account |

Try **Desktop setup → Review profile** to inspect proposed changes. Select **Back** to leave them alone. Individual changes take effect immediately. Undo is available for supported changes until you close the hub. External tools and volume controls manage their own changes.

After installation, open Roopantar from the app menu. To uninstall these two programs and the launcher, close their windows and run the following.

```sh
rm -f -- "$HOME/.local/bin/roopantar" "$HOME/.local/bin/roopantar-desktop"
rm -f -- "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.roopantar.Desktop.desktop"
```

Your desktop settings and personal configuration remain. Read the bundled RELEASE.md for support limits and LICENSE for redistribution terms.
