#!/usr/bin/env bash
# Stage the CLI beside the app, under the name Tauri looks for.
#
# The app ships `sight` as a sidecar and Tauri resolves the name from the
# build target: `src-tauri/binaries/sight-<triple>`, plus `.exe` on Windows.
# The file has to exist before `sight-app` is compiled, not only before it is
# bundled, because the resource list is checked by the build script. That is
# why CI runs this before any cargo command that touches the app.
#
# Usage: scripts/sidecar.sh [target-triple]
set -euo pipefail

cd "$(dirname "$0")/.."

target="${1:-}"
if [ -z "$target" ]; then
  target="$(rustc -vV | sed -n 's/^host: //p')"
fi

cargo build --release -p sight-cli --target "$target"

out="src-tauri/binaries/sight-$target"
mkdir -p src-tauri/binaries
cp "target/$target/release/sight" "$out"

# Windows adds an extension, and Tauri looks for the name with it.
if [ -f "target/$target/release/sight.exe" ]; then
  cp "target/$target/release/sight.exe" "$out.exe"
fi

echo "staged $out"
