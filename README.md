<p align="center">
  <kbd><strong>🏠 Home</strong></kbd> &nbsp;·&nbsp; <a href="docs/how-it-works.md">🧭 How it works</a> &nbsp;·&nbsp; <a href="docs/installation.md">🐧 Install</a> &nbsp;·&nbsp; <a href="docs/commands.md">⌨️ Commands</a> &nbsp;·&nbsp; <a href="docs/gallery.md">🎨 Gallery</a><br>
  <a href="docs/privacy.md">🔐 Privacy</a> &nbsp;·&nbsp; <a href="docs/maintenance.md">🛠️ Maintenance</a> &nbsp;·&nbsp; <a href="releases/v0.7.0.md">📦 Release</a> &nbsp;·&nbsp; <a href="docs/credits.md">💛 Credits</a>
</p>

<p align="center">
  <img src="docs/banner.svg" width="100%" alt="Roopantar — रूपांतर. Desktop customization for Linux, built with Rust and GTK 4.">
</p>

<p align="center">
  <strong>See exactly which desktop settings will change before you apply a profile.</strong><br>
  <a href="releases/v0.7.0.md">v0.7.0 · Carbon · Public Beta</a> &nbsp; · &nbsp; <a href="docs/installation.md">Install</a> &nbsp; · &nbsp; <a href="docs/media/roopantar-0.7.webm">Watch the 6-second demo</a> &nbsp; · &nbsp; <a href="LICENSE">MIT license</a>
</p>

Roopantar brings appearance, panels, file-manager preferences and system tools into one Linux app. It detects the desktop you already use, offers compatible controls and leaves unsupported settings alone. The standard build works offline and starts no background service.

> [!IMPORTANT]
> **Public beta · Active development**
> Roopantar has been tested on Fedora 44 with GNOME on Wayland. Other desktops have limited or simulated coverage. Review profile changes before applying them. Undo is available only while the hub stays open.
>
> [Report a bug](https://github.com/cyberhavik/Roopantar/issues/new) with your distribution, desktop version and steps to reproduce. For sensitive issues, follow the [security policy](SECURITY.md).

## 🚀 One-command install

Run as your regular Linux user, without sudo. Then open **Roopantar** from your app menu.

```sh
curl -fsSL https://github.com/cyberhavik/Roopantar/releases/download/v0.7.0/bootstrap.sh | sh
```

The [installer](bootstrap.sh) verifies the archive’s SHA-256 checksum before extraction. Fedora 44 x86-64 uses the prebuilt app and needs GTK 4. Other Linux systems build locally and need Rust 1.70+, Cargo, a C linker and GTK 4 development libraries. No system packages or desktop preferences are changed.

## 🎬 A quick tour

<p align="center">
  <a href="docs/media/roopantar-0.7.webm"><img src="docs/media/tour.gif" width="714" alt="Roopantar on GNOME moving from Desktop setup to Appearance, Files, and Panel and dock."></a>
</p>

<p align="center">
  <a href="docs/media/setup.png">Full-size screenshot</a> &nbsp; · &nbsp; <a href="docs/gallery.md">Screenshot gallery</a> &nbsp; · &nbsp; <a href="docs/media/roopantar-0.7.webm">Original WebM · 6.4 seconds</a>
</p>

## Try it without installing

From the source directory, use a regular Linux account with Rust, Cargo, a linker and GTK 4 installed.

```sh
cargo build --release --locked --offline --features desktop
./target/release/roopantar-desktop
```

**Have the Fedora 44 x86-64 archive?** Extract it and run `./roopantar-desktop`. To add Roopantar to your app menu, run `./install.sh` from either the extracted archive or the source directory. [Installation and compatibility](docs/installation.md) covers the prerequisites and the terminal-only build.

> [!TIP]
> **Try a change you can undo.** Under **Desktop setup**, switch **Accent color** from Copper to Teal. Only Roopantar changes color. Select **Undo** before closing the app to restore the previous accent.

## 🧭 How a profile works

![Detect the desktop, compare preferences, review differences, then apply or go back. Undo is available during the session.](docs/profile-flow.svg)

Choose **Review profile** to see the actual differences on your machine. For example, a GNOME user might see a clock format and a dock position. A Plasma user might see a color scheme. **Back** leaves the values untouched.

**Individual controls apply immediately.** Profile batches get a review step. Undo is available during the current session for supported changes made inside Roopantar. [See the full decision flow](docs/how-it-works.md).

## 🛠️ What you can do

| Where | Try this |
| --- | --- |
| **Appearance** | Choose Copper, Teal or Violet for Roopantar. Adjust native desktop controls where available. |
| **Panel & dock** | Open the shortcut bar, select an icon size and show or hide labels. On GNOME, adjust supported clock and dock options. |
| **Files & Windows** | Open your existing file manager. Change folder layout, click behavior or window focus where supported. |
| **Lock & login** | Find personal lock settings and compatible sign-in editors. The two affect different parts of the system. |
| **Input & sound** | Access pointer, keyboard and audio preferences or adjust output through an installed audio controller. |
| **System** | Inspect memory, processes and network counters. Search local names or find the largest files in a directory. |

<p align="center">
  <img src="docs/media/shortcuts.png" width="507" alt="Roopantar shortcut bar with Files, Search, Processes, Settings, Desktop and Terminal.">
</p>

## 🐧 Desktop support

**Tested on Fedora 44 x86-64 with GNOME on Wayland.** Plasma and Xfce adapters have simulated tests. Cinnamon, MATE, LXQt, COSMIC and other sessions offer different levels of integration. See the [desktop matrix](docs/installation.md#desktop-support) before relying on a particular control.

The CLI works without a graphical session or GTK. From a source checkout, try a local search with the same Rust engine used by the desktop app.

```sh
cargo build --release --locked --offline
./target/release/roopantar search "$HOME/Documents" invoice
```

## 📚 Documentation

| Guide | What you’ll find |
| --- | --- |
| 🧭 [How it works](docs/how-it-works.md) | Architecture, profile filtering, stale values and Undo |
| 🐧 [Installation](docs/installation.md) | Fedora archive, source builds, desktop support and troubleshooting |
| ⌨️ [Commands](docs/commands.md) | Six terminal commands, desktop shortcuts and search exclusions |
| 🎨 [Carbon gallery](docs/gallery.md) | Screenshots, video, appearance settings and motion |
| 🔐 [Privacy and safety](docs/privacy.md) | Local files, permissions and the optional installer |
| 🛠️ [Maintenance](docs/maintenance.md) | Upgrades, migration, removal and verification |
| 📦 [Release notes](releases/v0.7.0.md) | What ships in 0.7.0, known limits and checksums |
| 🧑‍💻 [Contributing](CONTRIBUTING.md) | Project structure, tests and desktop compatibility reports |
| 💛 [Credits](docs/credits.md) | Project origins and third-party notices |

[Read the installer](install.sh) · [Inspect the GNOME profile](src/profile.tsv) · [Security policy](SECURITY.md) · [MIT license](LICENSE)
