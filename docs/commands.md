<p align="center">
  <a href="../README.md">🏠 Home</a> &nbsp;·&nbsp; <a href="how-it-works.md">🧭 How it works</a> &nbsp;·&nbsp; <a href="installation.md">🐧 Install</a> &nbsp;·&nbsp; <kbd><strong>⌨️ Commands</strong></kbd> &nbsp;·&nbsp; <a href="gallery.md">🎨 Gallery</a><br>
  <a href="privacy.md">🔐 Privacy</a> &nbsp;·&nbsp; <a href="maintenance.md">🛠️ Maintenance</a> &nbsp;·&nbsp; <a href="../releases/v0.7.0.md">📦 Release</a> &nbsp;·&nbsp; <a href="credits.md">💛 Credits</a>
</p>

# ⌨️ Commands and shortcuts

Examples assume the installed commands are on your PATH. In a release folder, prefix them with `./`. In a source checkout after building, use `./target/release/`.

## Desktop entry points

| Command | Opens |
| --- | --- |
| `roopantar-desktop` | Desktop setup and customization |
| `roopantar-desktop --bar` | Standalone shortcut bar |
| `roopantar-desktop --tools` | System tools overview |
| `roopantar-desktop --browse` | Read-only folder browser |
| `roopantar-desktop --search` | Filename search |
| `roopantar-desktop --processes` | Process snapshot |

Inside the browser, select a folder to enter it or type a path and press <kbd>Enter</kbd>. In Search, type part of a filename and press <kbd>Enter</kbd>. Cancel stops scanning between filesystem operations. It cannot interrupt a blocked filesystem call.

## Terminal commands

| Example | Result |
| --- | --- |
| `roopantar status` | Kernel, architecture, uptime, load, memory and available battery data. This is also the default command. |
| `roopantar tasks` | Processes by resident memory, largest first. No process is stopped. |
| `roopantar network` | Local interface totals in MiB. These are counters, not live transfer speeds. |
| `roopantar files "$HOME"` | Up to 500 entries, directories first. A trailing slash marks a directory. |
| `roopantar search "$HOME/Documents" invoice` | Up to 500 case-insensitive filename or folder matches. File contents are never searched. |
| `roopantar large "$HOME/Downloads"` | Up to 100 regular files ranked by apparent size. Nothing gets deleted. |

Search and Largest files skip nested symbolic links and entries on different devices. The starting path is resolved before scanning. A mounted network directory can still be slow. For predictable results, start in a local folder you own.

## Exclude folders from recursive scans

Create `~/.config/roopantar/search-exclude.txt` or use `$XDG_CONFIG_HOME/roopantar/search-exclude.txt` if configured. Add one name or path segment sequence per line.

```text
# Skip build output and dependency trees
target
node_modules
.git
cache/thumbnails
```

A rule for `target` matches a whole path component, including `Target`, without matching `target-notes`. The last example matches consecutive components anywhere below the search root. The simple Files listing uses no exclusions.

[System data and privacy](privacy.md) · [Build and run tests](../CONTRIBUTING.md)
