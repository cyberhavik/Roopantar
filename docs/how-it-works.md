<p align="center">
  <a href="../README.md">🏠 Home</a> &nbsp;·&nbsp; <kbd><strong>🧭 How it works</strong></kbd> &nbsp;·&nbsp; <a href="installation.md">🐧 Install</a> &nbsp;·&nbsp; <a href="commands.md">⌨️ Commands</a> &nbsp;·&nbsp; <a href="gallery.md">🎨 Gallery</a><br>
  <a href="privacy.md">🔐 Privacy</a> &nbsp;·&nbsp; <a href="maintenance.md">🛠️ Maintenance</a> &nbsp;·&nbsp; <a href="../releases/v0.7.0.md">📦 Release</a> &nbsp;·&nbsp; <a href="credits.md">💛 Credits</a>
</p>

# 🧭 How Roopantar works

Roopantar reads the current session when you start the hub. Open **Desktop setup** to see the distribution, desktop and session type it detected. The distribution identifies the system. The active desktop and available settings determine which changes it can make.

## From profile to preferences

![A four-stage profile review with Back and Undo paths](profile-flow.svg)

Suppose your clock uses 12-hour time and the GNOME profile requests 24-hour time. **Review profile** lists that difference. If you change the clock in another app before selecting **Apply**, Roopantar rechecks the value and skips it. A second review shows the current state.

```mermaid
flowchart TD
    start["Open Desktop setup"] --> scope{"Which review?"}
    scope -->|Roopantar defaults| local["App colors, spacing and shortcut bar"]
    scope -->|Review profile| native["App settings plus compatible desktop values"]
    local --> compare["Read current values and omit matches"]
    native --> compare
    compare --> plan{"Review differences"}
    plan -->|Back| exit["Leave preferences alone"]
    plan -->|Apply| check{"Still writable and unchanged?"}
    check -->|No| skip["Skip this entry"]
    check -->|Yes| write["Write the new value"]
    write --> record["Keep successful changes in session memory"]
    record --> undo{"Undo requested?"}
    undo -->|Yes| verify{"Value still matches the applied value?"}
    verify -->|Yes| restore["Restore the prior value"]
    verify -->|No| preserve["Keep the external change"]
    undo -->|No| finish["Keep the new value"]
```

A batch can partly succeed. Read the result at the bottom of the window. **Undo** handles successful changes in reverse order. Closing the window ends the undo history. The desktop keeps values that were already written.

## Which component handles a change?

```mermaid
flowchart LR
    ui["GTK 4 hub"] --> plan["Profile planner"]
    plan --> local["Roopantar configuration"]
    plan --> gio["GSettings"]
    plan --> native["Plasma and Xfce utilities"]
    ui --> open["Installed preferences apps"]
    ui --> tools["Read-only tools"]
    cli["Terminal commands"] --> core["Shared Rust library"]
    tools --> core
    core --> fs["Local folders and Linux system counters"]
```

- [Profile planner](../src/hub/setup.rs) chooses applicable keys from the [GNOME preset](../src/profile.tsv) or the desktop adapter. The preset has 42 candidates. Installed extensions, writable settings and existing values determine how many appear.
- [Desktop adapters](../src/hub/platform.rs) map supported settings to GSettings, Xfce or Plasma. The shortcut bar is a regular window and reserves no screen space.
- [Hub](../src/hub.rs) handles direct edits, review and undo. External tools opened from the hub manage their own changes.
- [Rust library](../src/lib.rs) serves the [CLI](../src/main.rs) and [desktop utilities](../src/desktop.rs). File scans run on a worker. A new request supersedes an old scan between filesystem operations.

[Check desktop support](installation.md#desktop-support) · [Understand the limits of Undo](privacy.md)
