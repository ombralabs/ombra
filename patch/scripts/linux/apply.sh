#!/usr/bin/env bash
# This commit's patch series onto the base snapshot, the crates, then the integrity gate for both targets.
set -euo pipefail
source "$(dirname "$0")/env.sh"
source "$(dirname "$0")/lib.sh"
base_matches "$SRC" "$BASE_STAMP" || die "no current base in $SRC — run scripts/linux/fetch.sh"
reset_tree "$SRC"
apply_series "$SRC" "$REPO/patches/series" "$REPO/patches" || die "patch series did not apply"
python3 "$REPO/scripts/apply-branding.py" --src "$SRC"
copy_crates "$REPO" "$SRC"
# Both targets build from this one tree (the overlay applies for either), so both are verified.
for t in linux windows; do python3 "$REPO/scripts/verify_patches.py" --tree "$SRC" --target "$t"; done
echo "apply: $SRC = $CHROMIUM_VERSION + ungoogled + overlay + patches/series"
