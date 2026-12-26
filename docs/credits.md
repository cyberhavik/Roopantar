<p align="center">
  <a href="../README.md">🏠 Home</a> &nbsp;·&nbsp; <a href="how-it-works.md">🧭 How it works</a> &nbsp;·&nbsp; <a href="installation.md">🐧 Install</a> &nbsp;·&nbsp; <a href="commands.md">⌨️ Commands</a> &nbsp;·&nbsp; <a href="gallery.md">🎨 Gallery</a><br>
  <a href="privacy.md">🔐 Privacy</a> &nbsp;·&nbsp; <a href="maintenance.md">🛠️ Maintenance</a> &nbsp;·&nbsp; <a href="../releases/v0.7.0.md">📦 Release</a> &nbsp;·&nbsp; <kbd><strong>💛 Credits</strong></kbd>
</p>

# 💛 Credits and licensing

**Roopantar (रूपांतर)** means transformation. The project brings desktop preferences and small Rust utilities together on Linux.

## Project origins

The Linux implementation began as a separate project after a review of [HuhDept/WinRust](https://github.com/HuhDept/WinRust). Roopantar adapts the upstream search exclusion logic from [common/src/search/rules.rs at a4c3b16a](https://github.com/HuhDept/WinRust/blob/a4c3b16a56ad93fc3febeda4bd4e1654f1bc6601/common/src/search/rules.rs). See the [Linux implementation](../src/lib.rs) and [original MIT notice](../LICENSE-MIT).

The guide navigation follows the layout of [HavikShell](https://github.com/cyberhavik/HavikShell). The banner, diagrams and application captures in this repository were prepared for Roopantar.

## Platform components

Rust provides the core and command-line programs. GTK 4, GLib, GObject and GIO provide the Linux desktop interface. GNOME, KDE Plasma, Xfce and other desktop projects maintain their own settings tools. Installed utilities and themes remain subject to their respective licenses.

## License

Roopantar is distributed under the [MIT license](../LICENSE). Keep the copyright and permission notices when redistributing copies or substantial portions of the software.
