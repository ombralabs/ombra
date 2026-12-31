#!/usr/bin/env bash
# The base tree: Chromium $CHROMIUM_VERSION + its toolchain + ungoogled-chromium + ungoogled-chromium-windows, as one
# git snapshot (branch base) that apply.sh resets to. Nothing to do while the snapshot matches the pinned tags.
set -euo pipefail
source "$(dirname "$0")/env.sh"
source "$(dirname "$0")/lib.sh"
stamp="$BASE_STAMP"
base_matches "$SRC" "$stamp" && { echo "fetch: base is current ($stamp)"; exit 0; }

mkdir -p "$WORK"; cd "$WORK"
for r in "ungoogled-chromium:$UG_TAG" "ungoogled-chromium-windows:$UGW_TAG"; do
  d="${r%%:*}"
  [ -d "$d" ] || git clone -q "https://github.com/ungoogled-software/$d.git"
  git -C "$d" fetch -q --tags
  git -C "$d" -c advice.detachedHead=false checkout -q "${r#*:}"
done
UG="$WORK/ungoogled-chromium"; UGW="$WORK/ungoogled-chromium-windows"

# Overlay tags may lag Chromium: downloads.ini must never choose the source revision.
archive=${OMBRA_CHROMIUM_ARCHIVE:-$WORK/download_cache/chromium-$CHROMIUM_VERSION.tar.xz}
if [ ! -f "$archive" ]; then
  mkdir -p "$(dirname "$archive")"
  curl -fL --retry 3 -o "$archive.part" "https://storage.googleapis.com/chromium-browser-official/chromium-$CHROMIUM_VERSION.tar.xz"
  echo "$CHROMIUM_ARCHIVE_SHA256  $archive.part" | sha256sum -c --status - || die "Chromium archive sha256 differs from pins.env"
  mv "$archive.part" "$archive"
fi
echo "$CHROMIUM_ARCHIVE_SHA256  $archive" | sha256sum -c --status - || die "Chromium archive sha256 differs from pins.env"
# Validate the archive before replacing a previous source tree.
rm -rf "$WORK/chromium-$CHROMIUM_VERSION"
mkdir -p "$SRC"
tar -xf "$archive" --strip-components=1 -C "$SRC"
actual=$(sed 's/.*=//' "$SRC/chrome/VERSION" | paste -sd. -)
[ "$actual" = "$CHROMIUM_VERSION" ] || die "archive contains Chromium $actual, expected $CHROMIUM_VERSION"
# win_build_output stays: on a Linux host midl.py and message_compiler.py only copy these MIDL/mc outputs (there is no
# midl.exe or mc.exe to make them), and ungoogled's list prunes the .tlb/.bin among them
grep -v 'win_build_output/' "$UG/pruning.list" > "$WORK/pruning.list"
python3 "$UG/utils/prune_binaries.py" "$SRC" "$WORK/pruning.list"

# Windows-only DEPS (condition checkout_win) that downloads.py does not bring: the exact pinned revisions.
dep() { # url rev dest
  grep -qF "$2" "$SRC/DEPS" || die "$3 revision is not in the pinned Chromium DEPS"
  git clone -q "$1" "$SRC/$3" && git -C "$SRC/$3" -c advice.detachedHead=false checkout -q "$2"
}
dep https://chromium.googlesource.com/external/github.com/microsoft/webauthn.git ef82c157125a0490e05f6ea82a7adb1b8e1bad08 third_party/microsoft_webauthn/src
dep https://chromium.googlesource.com/external/github.com/microsoft/DirectX-Headers.git 07b94cba474be6cdfd934febdbd0b21ca0524187 third_party/microsoft_dxheaders/src
dep https://chromium.googlesource.com/external/github.com/microsoft/multimedia-redirection.git 8b1d8893d126547309f1bab8d8232418aa7c7109 third_party/microsoft_multimedia_redirection/src

"$REPO/scripts/linux/toolchain.sh"

# The base minus inox 0019: it makes the Battery Status API answer with defaults on every machine, a headless tell.
skip="extra/inox-patchset/0019-disable-battery-status-service.patch"
grep -qxF "$skip" "$UG/patches/series" || die "$skip is not in the ungoogled series — revisit the skip in fetch.sh"
f="$WORK/ug-filtered"; rm -rf "$f"; mkdir "$f"
for d in "$UG"/patches/*/; do ln -s "$d" "$f/$(basename "$d")"; done
grep -vxF "$skip" "$UG/patches/series" > "$f/series"
python3 "$UG/utils/patches.py" apply "$SRC" "$f"
# The pinned Chromium Windows TypeScript package already supplies these four hunks.
ts_patch=ungoogled-chromium/windows/windows-fix-typescript-lib-dom.patch
grep -qxF "$ts_patch" "$UGW/patches/series" || die "$ts_patch is not in the overlay — revisit the dependency proof"
echo "$TYPESCRIPT_WINDOWS_DOM_SHA256  $SRC/third_party/typescript/windows-amd64/src/lib/lib.dom.d.ts" | sha256sum -c --status - \
  || die "Windows TypeScript differs from the verified Chromium package"
patch -p1 --batch --dry-run --reverse --fuzz=0 -d "$SRC" -i "$UGW/patches/$ts_patch" > "$WORK/windows-typescript-overlay-proof.log"
f="$WORK/ugw-filtered"; rm -rf "$f"; mkdir "$f"
for d in "$UGW"/patches/*/; do ln -s "$d" "$f/$(basename "$d")"; done
grep -vxF "$ts_patch" "$UGW/patches/series" > "$f/series"
printf '%s supplied by Chromium CIPD %s; exact reverse proof passed\n' "$ts_patch" "$TYPESCRIPT_CIPD_VERSION" >> "$WORK/windows-typescript-overlay-proof.log"
python3 "$UG/utils/patches.py" apply "$SRC" "$f"

snapshot_base "$SRC" "$stamp"
echo "fetch: base made ($stamp)"
