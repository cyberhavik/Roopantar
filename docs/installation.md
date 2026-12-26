<p align="center">
  <a href="../README.md">🏠 Home</a> &nbsp;·&nbsp; <a href="how-it-works.md">🧭 How it works</a> &nbsp;·&nbsp; <kbd><strong>🐧 Install</strong></kbd> &nbsp;·&nbsp; <a href="commands.md">⌨️ Commands</a> &nbsp;·&nbsp; <a href="gallery.md">🎨 Gallery</a><br>
  <a href="privacy.md">🔐 Privacy</a> &nbsp;·&nbsp; <a href="maintenance.md">🛠️ Maintenance</a> &nbsp;·&nbsp; <a href="../releases/v0.7.0.md">📦 Release</a> &nbsp;·&nbsp; <a href="credits.md">💛 Credits</a>
</p>

# 🐧 Installation and compatibility

**Public beta.** Check the [desktop support matrix](#desktop-support) before applying a profile. Undo history ends when you close the hub.

Run Roopantar as your normal user. You can try the app before adding a launcher. The standard installer refuses to run as root.

## 🚀 One-command install

Run as your regular Linux user, without sudo. Then open **Roopantar** from your app menu.

```sh
curl -fsSL https://github.com/cyberhavik/Roopantar/releases/download/v0.7.0/bootstrap.sh | sh
```

The [installer](../bootstrap.sh) verifies the archive’s SHA-256 checksum before extraction. Fedora 44 x86-64 uses the prebuilt app and needs GTK 4. Other Linux systems build locally and need Rust 1.70+, Cargo, a C linker and GTK 4 development libraries. No system packages or desktop preferences are changed.

You’ll need curl, a POSIX shell, tar, gzip and sha256sum. The command runs a downloaded script. To inspect it first, open the installer link above or use the manual instructions below. Repeating the command updates the two user binaries and the menu entry.

## Choose a build

| What you have | What to do |
| --- | --- |
| Fedora 44 x86-64 and GTK 4 | Use the Fedora archive or build from source. |
| Another Linux distribution or CPU | Build locally against the libraries on that system. |
| A terminal, server or SSH session | Build the CLI without GTK. |

## Fedora archive

From the folder containing the archive and the release checksum file, verify the archive before extracting it. If you downloaded both archives, use `sha256sum -c SHA256SUMS` instead.

```sh
grep '  Roopantar-Fedora44-x86_64.tar.gz$' SHA256SUMS | sha256sum -c -
mkdir -p roopantar-0.7
tar -xzf Roopantar-Fedora44-x86_64.tar.gz -C roopantar-0.7
cd roopantar-0.7
./roopantar-desktop
```

A matching checksum confirms that the file matches the supplied digest. Get the digest from a trusted copy of the release. It is not a signature.

## Build from source

Use Rust 1.70 or newer, Cargo, a native linker and the Rust standard library for your target. The GTK build also links to GTK 4, GObject, GIO and GLib. Your distribution may package the libraries and linker files separately. There are no third-party Cargo dependencies.

If you have the source archive, extract it first.

```sh
tar -xzf Roopantar-source.tar.gz
cd Roopantar
```

From the directory containing [Cargo.toml](../Cargo.toml), build both programs.

```sh
cargo build --release --locked --offline --features desktop
./target/release/roopantar-desktop
```

For the CLI alone, run the following from the same directory.

```sh
cargo build --release --locked --offline
./target/release/roopantar status
```

## Add an application launcher

Run `./install.sh` from the source directory or extracted Fedora folder. The [installer](../install.sh) builds from source when it finds Cargo.toml. Otherwise it uses the adjacent binaries. It writes two commands and one launcher.

| Item | Default location |
| --- | --- |
| Desktop app | `~/.local/bin/roopantar-desktop` |
| Terminal utility | `~/.local/bin/roopantar` |
| Menu entry | `~/.local/share/applications/io.roopantar.Desktop.desktop` |

The launcher follows `XDG_DATA_HOME` when set. Open **Roopantar** from the app menu or run `"$HOME/.local/bin/roopantar-desktop"`. If the short command cannot be found, check whether `~/.local/bin` is in your shell’s PATH.

## Desktop support

| Desktop | Profile support | Verification |
| --- | --- | --- |
| GNOME | Appearance, clock, supported window controls, Nautilus, wallpaper fit and enabled compatible extensions | Fedora 44 x86-64, GNOME on Wayland |
| KDE Plasma | Breeze Dark where `kreadconfig6` or `kreadconfig5` can read the prior scheme and `plasma-apply-colorscheme` is present | Simulated command tests |
| Xfce | Existing cursor, animation, focus and Thunar properties via `xfconf-query` | Simulated command tests |
| Cinnamon and MATE | Animation and folder preferences when Nemo or Caja schemas are available | Detection and UI checks only |
| LXQt, COSMIC, Sway, Hyprland and other sessions | Roopantar appearance, shortcut bar and available external preferences | Limited integration, no full-session validation |

Desktop names supplied to a smoke test exercise routing only. They do not establish that those desktop sessions work on every distribution.

## Common startup problems

- **No graphical display** — Start the desktop app inside a graphical login session. The CLI can run over SSH.
- **Missing GTK shared library** — Install your distribution’s GTK 4 runtime and linker dependencies or use the CLI build.
- **No proposed changes** — Your values may already match. Check the active desktop and unavailable count. Refresh after enabling a compatible extension.
- **Missing login editor** — Roopantar can open supported installed editors. It never supplies a replacement login manager.

[Explore the first-run screen](gallery.md) · [Update or uninstall](maintenance.md)
