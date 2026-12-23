#!/usr/bin/env bash
# Stage the Patronus PDF Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.patronuspdf-nightly"
mv "$stage/bin/patronuspdf" "$stage/bin/.patronuspdf-nightly/patronuspdf"
cp "$here/nightly-arch-launch.sh" "$stage/bin/patronuspdf"
chmod 755 "$stage/bin/patronuspdf"
# Keep OCR models under share/patronuspdf-nightly so the Arch nightly package can install
# side-by-side with stable com.patronus.patronuspdf without file conflicts on /usr/share/patronuspdf.
if [[ -d "$stage/share/patronuspdf" ]]; then
  mv "$stage/share/patronuspdf" "$stage/share/patronuspdf-nightly"
fi
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
