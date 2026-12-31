#!/usr/bin/env bash
# Move the Chromium checkout to the pinned version and fetch the pinned ungoogled tooling.
set -euo pipefail
source "$(dirname "$0")/env.sh"
[ -d "$SRC/.git" ] || die "$SRC is not a Chromium checkout"
mkdir -p "$OMBRA_WORK"

# 1. The tag has to be local: reset.py checks it out and gclient is pinned to its commit.
if ! git -C "$SRC" rev-parse -q --verify "refs/tags/$CHROMIUM_VERSION^{commit}" >/dev/null; then
  git -C "$SRC" fetch origin "refs/tags/$CHROMIUM_VERSION:refs/tags/$CHROMIUM_VERSION"
fi
REV="$(git -C "$SRC" rev-parse "refs/tags/$CHROMIUM_VERSION^{commit}")"

# 2. ungoogled tooling at the pinned tags; reset.py reads their series to know which repos patches touch
clone_at() { # url dir tag
  [ -d "$2/.git" ] || git clone --quiet "$1" "$2"
  git -C "$2" fetch --quiet --tags origin
  git -C "$2" -c advice.detachedHead=false checkout --quiet --force "refs/tags/$3"
}
clone_at https://github.com/ungoogled-software/ungoogled-chromium.git "$UG_DIR" "$UG_TAG"
clone_at https://github.com/ungoogled-software/ungoogled-chromium-windows.git "$UGW_DIR" "$UGW_TAG"

# 3. Clean tree (local edits are backed up first).
"$PY" "$OMBRA_REPO/scripts/mac/reset.py" --src "$SRC" --tag "$CHROMIUM_VERSION" \
  --backup-root "$OMBRA_WORK/backups" \
  --patch-dir "$UG_DIR/patches" --patch-dir "$UGW_DIR/patches" --patch-dir "$OMBRA_REPO/patches"

# 4. Dependencies cloned without history (--no-history) cannot move to another revision
#    cheaply: a plain fetch in a shallow repo pulls that repo's whole history. Drop the clean
#    shallow ones whose pinned revision differs; gclient re-clones them shallow at the new one.
#    prune_shallow.py keeps anything with local changes (nested repositories included) or
#    whose `git status` fails; repos nested inside another dependency are not pinned by src's
#    tree and are left alone.
"$PY" "$OMBRA_REPO/scripts/mac/prune_shallow.py" --src "$SRC" --rev "$REV"

# 5. Dependencies + hooks of the pinned version. No --reset: a dependency outside every patch
#    layer that has local edits makes gclient stop instead of silently losing them.
cd "$CHROMIUM_ROOT"
gclient sync --revision "src@$REV" -D --no-history

# The shared Windows overlay checks declarations supplied by Chromium's pinned CIPD package.
printf 'chromium/third_party/typescript/windows-amd64 %s\n' "$TYPESCRIPT_WINDOWS_INSTANCE" > "$OMBRA_WORK/windows-typescript.ensure"
cipd ensure -root "$SRC/third_party/typescript/windows-amd64/src" -ensure-file "$OMBRA_WORK/windows-typescript.ensure"

# Chromium 159's pinned Clang/LLD supports the macOS 27 SDK.
"$SRC/third_party/llvm-build/Release+Asserts/bin/ld64.lld" --version >/dev/null \
  || die "the pinned ld64.lld does not run"

echo "OK: $SRC at $CHROMIUM_VERSION ($REV); ungoogled $UG_TAG, overlay $UGW_TAG"
