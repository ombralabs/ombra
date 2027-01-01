#!/usr/bin/env bash
# Clean tree -> ungoogled base -> ungoogled-windows overlay -> our series (quilt) -> integrity gate.
set -euo pipefail
source "$(dirname "$0")/env.sh"
require_gnu_patch
for d in "$UG_DIR" "$UGW_DIR"; do
  [ -f "$d/patches/series" ] || die "$d is missing — run scripts/mac/sync.sh first"
done

"$PY" "$OMBRA_REPO/scripts/mac/reset.py" --src "$SRC" --tag "$CHROMIUM_VERSION" \
  --backup-root "$OMBRA_WORK/backups" \
  --patch-dir "$UG_DIR/patches" --patch-dir "$UGW_DIR/patches" --patch-dir "$OMBRA_REPO/patches"

# The base minus inox 0019: it makes the Battery Status API answer with the defaults (charging, level 1,
# chargingTime 0) on every machine — the classic headless/VM tell, and a MacBook persona must report its
# real battery like stock Chrome. Same filtered-copy trick as for the overlay below.
UG_SKIP="extra/inox-patchset/0019-disable-battery-status-service.patch"
grep -qxF "$UG_SKIP" "$UG_DIR/patches/series" || die "$UG_SKIP is not in the ungoogled series — revisit the skip in apply.sh"
UG_MAC="$OMBRA_WORK/ug-mac"
rm -rf "$UG_MAC"; mkdir -p "$UG_MAC"
for d in "$UG_DIR"/patches/*/; do ln -s "$d" "$UG_MAC/$(basename "$d")"; done
grep -vxF "$UG_SKIP" "$UG_DIR/patches/series" > "$UG_MAC/series"
echo "== ungoogled-chromium base ($UG_TAG, minus $UG_SKIP)"
"$PY" "$UG_DIR/utils/patches.py" apply "$SRC" "$UG_MAC"

# The overlay minus windows-fix-building-gn.patch: it edits gn's own sources (tools/gn/build/...),
# which only the Chromium tarball carries — a gclient checkout gets gn from CIPD. The rest is
# inert on macOS but required: windows-fix-command-ids.patch prepares chrome_command_ids.h for 905.
# patches.py reads <dir>/series and resolves names against <dir>, hence a filtered copy.
UGW_SKIP="ungoogled-chromium/windows/windows-fix-building-gn.patch"
grep -qxF "$UGW_SKIP" "$UGW_DIR/patches/series" || die "$UGW_SKIP is not in the overlay series — revisit the skip in apply.sh"
ts_patch=ungoogled-chromium/windows/windows-fix-typescript-lib-dom.patch
grep -qxF "$ts_patch" "$UGW_DIR/patches/series" || die "$ts_patch is not in the overlay — revisit the dependency proof"
actual=$(shasum -a 256 "$SRC/third_party/typescript/windows-amd64/src/lib/lib.dom.d.ts" | awk '{print $1}')
[ "$actual" = "$TYPESCRIPT_WINDOWS_DOM_SHA256" ] || die "Windows TypeScript differs from the verified Chromium package"
"$PATCH_BIN" -p1 --batch --dry-run --reverse --fuzz=0 -d "$SRC" -i "$UGW_DIR/patches/$ts_patch" > "$OMBRA_WORK/windows-typescript-overlay-proof.log"
printf '%s supplied by Chromium CIPD %s; exact reverse proof passed\n' "$ts_patch" "$TYPESCRIPT_WINDOWS_INSTANCE" >> "$OMBRA_WORK/windows-typescript-overlay-proof.log"
UGW_MAC="$OMBRA_WORK/ugw-mac"
rm -rf "$UGW_MAC"; mkdir -p "$UGW_MAC"
ln -s "$UGW_DIR/patches/ungoogled-chromium" "$UGW_MAC/ungoogled-chromium"
grep -vxF "$UGW_SKIP" "$UGW_DIR/patches/series" | grep -vxF "$ts_patch" > "$UGW_MAC/series"
echo "== ungoogled-chromium-windows overlay ($UGW_TAG, minus $UGW_SKIP)"
"$PY" "$UG_DIR/utils/patches.py" apply "$SRC" "$UGW_MAC"

echo "== Ombra series (quilt)"
grep -qxF '/.pc/' "$SRC/.git/info/exclude" 2>/dev/null || echo '/.pc/' >> "$SRC/.git/info/exclude"
"$OMBRA_REPO/scripts/mac/q" push -a -q
"$PY" "$OMBRA_REPO/scripts/apply-branding.py" --src "$SRC"

echo "== ombra-humanize crate (linked from this repository, patch 135 builds it)"
ln -sfn "$OMBRA_REPO/crates/ombra-humanize" "$SRC/ombra/humanize/crate"

echo "== ombra-captcha crate (linked from this repository, patch 970 builds it)"
ln -sfn "$OMBRA_REPO/crates/ombra-captcha" "$SRC/ombra/captcha/crate"

echo "== integrity gate"
"$PY" "$OMBRA_REPO/scripts/verify_patches.py" --tree "$SRC" --target mac

echo "OK: $SRC = $CHROMIUM_VERSION + ungoogled + overlay + patches/series"
