<p align="center">
  <a href="../README.md">🏠 Home</a> &nbsp;·&nbsp; <a href="how-it-works.md">🧭 How it works</a> &nbsp;·&nbsp; <a href="installation.md">🐧 Install</a> &nbsp;·&nbsp; <a href="commands.md">⌨️ Commands</a> &nbsp;·&nbsp; <a href="gallery.md">🎨 Gallery</a><br>
  <kbd><strong>🔐 Privacy</strong></kbd> &nbsp;·&nbsp; <a href="maintenance.md">🛠️ Maintenance</a> &nbsp;·&nbsp; <a href="../releases/v0.7.0.md">📦 Release</a> &nbsp;·&nbsp; <a href="credits.md">💛 Credits</a>
</p>

# 🔐 Privacy and safety

The standard release runs as your user. It includes no telemetry, account sign-in, background service, automatic updater or package installer. Opening the hub reads local configuration. Applying a preset is a separate action.

## Where changes go

| Action | Effect | Covered by session Undo? |
| --- | --- | --- |
| Change a Roopantar accent, spacing or bar option | Writes one local preference | Yes |
| Choose a supported desktop setting | Writes through the active desktop’s preferences interface | Yes, if the value still matches |
| Review a profile and go Back | Shows the proposed differences | No write to undo |
| Apply a profile | Rechecks each listed value and writes eligible entries | Yes, as one batch |
| Open a preferences app or login editor | Launches another program | Changes there belong to that program |
| Adjust output volume | Calls an installed sound controller | No |
| Browse, search or inspect processes | Reads directory metadata or Linux counters | No write to undo |

**Keep Roopantar open while checking a change.** History is held in memory and ends when you close the hub. If another program changes a value after you apply it, Undo skips the conflicting entry. Roopantar does not keep a system restore point.

## Configuration files

The default folder is `~/.config/roopantar`. An absolute `XDG_CONFIG_HOME` changes the local preference location. The files `palette`, `spacing`, `bar-size` and `bar-title` hold app values. The optional [search exclusion file](commands.md#exclude-folders-from-recursive-scans) controls recursive scans.

When a value is missing, Roopantar can read its previous counterpart under `winrust`. It writes new app preferences under `roopantar`. A legacy exclusion file is read only when the new file is absent.

## What can leave the machine?

The default profile and system snapshots need no internet connection. File operations may access network mounts you select. Apps opened from the hub follow their own privacy and network policies. Process and filename listings can contain personal details. Review screenshots before sharing them.

## Sign-in and optional software

A personal lock screen and a system login screen use different settings. Roopantar can open an installed login editor. It does not edit system authentication rules. A separate editor may request elevated access.

The optional `online-setup` Cargo feature is excluded from the standard build. With that feature, reviewed actions can install packages via PackageKit, add a user Flathub remote, install Flatpaks or enable GNOME extensions. Extensions run inside the desktop session. Installation and removal fall outside preference Undo. Real third-party installation was not tested for this release.

[Report a security concern](../SECURITY.md) · [Maintenance](maintenance.md)
