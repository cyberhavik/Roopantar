# Contributing to Roopantar

Start with a short description of the user-visible change. For desktop compatibility work, include the distribution, desktop version, Wayland or X11 session, available tools and whether you tested on a real session or a simulated backend.

## Code map

| Path | Responsibility |
| --- | --- |
| [src/lib.rs](src/lib.rs) and [src/main.rs](src/main.rs) | Read-only Linux tools and CLI |
| [src/desktop.rs](src/desktop.rs) and [src/desktop.ui](src/desktop.ui) | GTK utilities and file scanning worker |
| [src/hub.rs](src/hub.rs) | Preferences UI, actions and session Undo |
| [src/hub/platform.rs](src/hub/platform.rs) | Session detection, local configuration and desktop adapters |
| [src/hub/setup.rs](src/hub/setup.rs) and [src/profile.tsv](src/profile.tsv) | Profile review, filtering and optional setup |
| [src/hub.ui](src/hub.ui) and [src/hub.css](src/hub.css) | Carbon layout and styling |

## Verify your changes

Run from the source root. Use the memory settings backend for tests and keep the tests serial. Desktop smoke checks require a working graphical session.

```sh
GSETTINGS_BACKEND=memory cargo test --locked --offline --features desktop -- --test-threads=1
cargo build --release --locked --offline --features desktop
./target/release/roopantar-desktop --check-hub
./target/release/roopantar-desktop --check-bar
./target/release/roopantar-desktop --smoke-test
```

For changes to the optional installer, also run its isolated command tests.

```sh
GSETTINGS_BACKEND=memory cargo test --locked --offline --features online-setup -- --test-threads=1
```

A new adapter should tolerate missing utilities and locked settings, avoid overwriting values changed after preview, and keep the UI responsive. Add a test with a temporary configuration and fake commands. Document any real-session testing separately.

## Documentation and releases

Use relative links and keep screenshots free of private filenames, notifications and credentials. Run `python3 scripts/check-docs.py` to check repository links and local media. The [0.7.0 notes](releases/v0.7.0.md) describe the expected artifacts.

Contributions are covered by the [MIT license](LICENSE). Report sensitive problems through the [security policy](SECURITY.md).

On Fedora 44 x86-64, run `./scripts/package-release.sh` from a clean commit to build the two archives and SHA256SUMS under `target/release-files`. The script stages a fresh source tree from Git, checks the docs, runs the default tests and builds the offline binaries. It copies the release description to RELEASE.md. It never uploads artifacts or changes Git tags.
