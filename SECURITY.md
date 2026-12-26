# Security policy

Roopantar 0.7.x is in public beta and under active development. Include your exact build, Linux distribution, desktop session and enabled Cargo features in a report.

## Reporting a concern

If the repository host offers private security reporting, use that channel. Otherwise ask the maintainer for a private contact in a public issue without posting sensitive details. Do not attach passwords, access tokens, full environment dumps, private directory listings or unredacted logs.

Describe what you expected, what happened and whether the standard build or optional online installer was involved. Include a minimal, non-sensitive example if available.

## Scope

The standard release runs without root privileges. Profile changes, local configuration handling, application launches and the optional installer deserve particular care. A launcher can start an independent program with its own behavior. See [Privacy and safety](docs/privacy.md) for limits on Undo and network access.
