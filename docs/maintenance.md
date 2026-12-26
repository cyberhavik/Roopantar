<p align="center">
  <a href="../README.md">🏠 Home</a> &nbsp;·&nbsp; <a href="how-it-works.md">🧭 How it works</a> &nbsp;·&nbsp; <a href="installation.md">🐧 Install</a> &nbsp;·&nbsp; <a href="commands.md">⌨️ Commands</a> &nbsp;·&nbsp; <a href="gallery.md">🎨 Gallery</a><br>
  <a href="privacy.md">🔐 Privacy</a> &nbsp;·&nbsp; <kbd><strong>🛠️ Maintenance</strong></kbd> &nbsp;·&nbsp; <a href="../releases/v0.7.0.md">📦 Release</a> &nbsp;·&nbsp; <a href="credits.md">💛 Credits</a>
</p>

# 🛠️ Update, restore or remove

## Before updating

Finish any pending changes and use **Undo** while the original hub is still open. Then close the hub, shortcut bar and utilities. Keep a copy of your previous archive if you may want to return to it.

## Upgrade

Verify the new archive, extract it into a fresh directory and run `./install.sh` as your regular user. To upgrade from source, run the installer from the updated checkout. The installer replaces the two user binaries and the application launcher. It leaves app preferences in place.

If you used the earlier WinRust Linux build, missing preferences and search exclusions fall back to the old folder. The new installer leaves the old launcher and binaries untouched. You may see both names in the app menu until you remove the old launcher.

## Restore preferences

- **One recent change** — Select **Undo** before exiting. If a different app changed a value, check it in that app.
- **Roopantar appearance and bar settings** — Open **Desktop setup → Roopantar defaults → Review**. Check the values before choosing Apply.
- **A desktop setting after closing Roopantar** — Use your desktop’s settings panel or set the value manually in the hub. The default profile is a preset, not a backup of your old desktop.

## Uninstall the user installation

Close all Roopantar windows. The following removes only the two installed executables and the launcher created by [install.sh](../install.sh).

```sh
rm -f -- "$HOME/.local/bin/roopantar" "$HOME/.local/bin/roopantar-desktop"
rm -f -- "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.roopantar.Desktop.desktop"
```

This leaves personal configuration, external packages and desktop settings intact. To retain a backup while removing app preferences from use, rename the Roopantar configuration folder. A legacy WinRust folder can still supply fallback values.

## Verify a source build

Run the checks in [Contributing](../CONTRIBUTING.md). For a downloaded archive, see [checksum verification](installation.md#fedora-archive). If the file fails verification, discard that downloaded copy and obtain a fresh one from a trusted source.
