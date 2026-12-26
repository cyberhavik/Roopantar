#!/bin/sh
# Build from a clean snapshot of the committed tree, never from stray local files.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
out=${1:-"$root/target/release-files"}
mkdir -p "$out"
out=$(cd "$out" && pwd)
git diff --quiet HEAD -- || { echo 'Commit tracked changes before packaging.' >&2; exit 1; }
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
git archive --format=tar.gz --prefix=Roopantar/ -o "$tmp/Roopantar-source.tar.gz" HEAD
tar -xzf "$tmp/Roopantar-source.tar.gz" -C "$tmp"
cd "$tmp/Roopantar"
if [ "$(uname -m)" != x86_64 ] || ! grep -q '^ID=fedora$' /etc/os-release || ! grep -q '^VERSION_ID=44$' /etc/os-release; then
    echo 'The prebuilt archive label is reserved for Fedora 44 x86-64.' >&2
    exit 1
fi
python3 scripts/check-docs.py
GSETTINGS_BACKEND=memory cargo test --locked --offline --features desktop -- --test-threads=1
cargo build --release --locked --offline --features desktop
mkdir "$tmp/bundle"
cp target/release/roopantar target/release/roopantar-desktop LICENSE LICENSE-MIT install.sh "$tmp/bundle"
cp scripts/quick-start.md "$tmp/bundle/README.md"
cp releases/v0.7.0.md "$tmp/bundle/RELEASE.md"
tar -czf "$tmp/Roopantar-Fedora44-x86_64.tar.gz" -C "$tmp/bundle" README.md RELEASE.md LICENSE LICENSE-MIT install.sh roopantar roopantar-desktop
cd "$tmp"
sha256sum Roopantar-Fedora44-x86_64.tar.gz Roopantar-source.tar.gz > SHA256SUMS
cp Roopantar-Fedora44-x86_64.tar.gz Roopantar-source.tar.gz SHA256SUMS "$out/"
cp bundle/RELEASE.md "$out/"
printf 'Release files written to %s\n' "$out"
