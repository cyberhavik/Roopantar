#!/bin/sh
# Roopantar v0.7.0. Run as a regular user. No sudo or system package changes.
# Keep the invocation last so a truncated download cannot run a partial installer.
install_roopantar() (
    set -eu
    fail() { printf 'Roopantar: %s\n' "$*" >&2; exit 1; }
    [ "$(uname -s)" = Linux ] || fail 'This release supports Linux only.'
    [ "$(id -u)" != 0 ] || fail 'Run this without sudo, from your own account.'
    case "${HOME:-}" in /*) ;; *) fail 'HOME must be an absolute path.' ;; esac
    for tool in curl tar gzip sha256sum mktemp install; do
        command -v "$tool" >/dev/null 2>&1 || fail "Install $tool and try again."
    done
    base=https://github.com/cyberhavik/Roopantar/releases/download/v0.7.0
    os=unknown
    version=unknown
    if [ -r /etc/os-release ]; then
        os=$(sed -n 's/^ID=//p' /etc/os-release | tr -d "\"'")
        version=$(sed -n 's/^VERSION_ID=//p' /etc/os-release | tr -d "\"'")
    fi
    case "$os:$version:$(uname -m)" in
        fedora:44:x86_64)
            archive=Roopantar-Fedora44-x86_64.tar.gz
            digest=086b9b9638baeee6578727196adb38f438cfb2d4bcd895ab7bd235490d01b685
            folder=.
            ;;
        *)
            archive=Roopantar-source.tar.gz
            digest=27fcd8ce7181c42f7f4948f2ab4e773f4146174ecd6b63ac34fc5214867d1706
            folder=Roopantar
            for tool in cargo rustc cc; do
                command -v "$tool" >/dev/null 2>&1 ||
                    fail "Local build requires $tool. Install Rust 1.70+, Cargo, a C linker and GTK 4 development libraries."
            done
            ;;
    esac
    work=$(mktemp -d)
    trap 'rm -rf -- "$work"' EXIT
    trap 'exit 1' HUP INT TERM
    printf 'Roopantar 0.7.0 · downloading %s\n' "$archive"
    curl -fsSL --proto '=https' --proto-redir '=https' --retry 2 -o "$work/$archive" "$base/$archive"
    (cd "$work" && printf '%s  %s\n' "$digest" "$archive" | sha256sum -c -) ||
        fail 'Checksum mismatch. Nothing was installed.'
    tar -xzf "$work/$archive" -C "$work"
    if [ "$folder" = . ]; then
        if command -v ldd >/dev/null 2>&1; then
            deps=$(LC_ALL=C ldd "$work/roopantar-desktop" 2>&1) || fail 'Unable to load the desktop binary. Check the GTK 4 runtime.'
            case "$deps" in *'not found'*) fail 'Missing runtime libraries. Install GTK 4 and its dependencies first.' ;; esac
        fi
    else
        printf 'Building locally using Rust and GTK 4…\n'
        export CARGO_TARGET_DIR="$work/Roopantar/target"
    fi
    sh "$work/$folder/install.sh"
)
install_roopantar
