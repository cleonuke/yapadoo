#!/usr/bin/env bash
# Downloads the voice detector, language detector and model packs into models/, and checks them.
# Usage: scripts/get-models.sh [pack...]   (default: en-ru-uk bn; names are in languages.rs)
set -euo pipefail
cd "$(dirname "$0")/.."
list=crates/yapadoo-core/src/languages.rs
base=$(sed -n 's/^pub const MODEL_BASE_URL.*"\(.*\)";/\1/p' $list)
mkdir -p models
get() {
  [ -f "models/$1" ] && return
  curl -fsSL --retry 3 -o "models/$1.gz" "$base/$1.gz"
  actual=$( (sha256sum "models/$1.gz" 2>/dev/null || shasum -a 256 "models/$1.gz") | cut -d' ' -f1)
  [ "$actual" = "$2" ] || { echo "checksum mismatch: $1" >&2; rm "models/$1.gz"; exit 1; }
  gunzip "models/$1.gz"
}
get silero_vad.onnx 4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13
get tinylid.bin 3c5a84e8ef21c8245f07a9fe1f3ea2c0bf1366b2a2db7ecc26668d491ecf8e79
[ $# -gt 0 ] || set -- en-ru-uk bn
for pack in "$@"; do
  sum=$(tr -d ' \n' <$list | awk '{ gsub(/Pack[{]/, "\nPack{"); print }' | sed -n "s/^Pack{name:\"$pack\",gz_sha256:\"\([0-9a-f]*\)\".*/\1/p")
  [ -n "$sum" ] || { echo "unknown pack: $pack" >&2; exit 1; }
  get "$pack.tzf" "$sum"
done
