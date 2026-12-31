# Shared environment for the Linux patch pipeline. Source it from the other scripts; do not run it.
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORK="${OMBRA_BUILD:-$HOME/ombra-build}"
TOOLS="$WORK/tools"

die() { echo "ERROR: $*" >&2; exit 1; }

. "$REPO/config/pins.env"
CHROMIUM_VERSION="$(tr -d '[:space:]' < "$REPO/UPSTREAM_REVISION")"
[ -n "$CHROMIUM_VERSION" ] || die "cannot read UPSTREAM_REVISION"
SRC="$WORK/chromium-$CHROMIUM_VERSION/src"
# what fetch.sh made the base snapshot from; bump BASE_REV when what goes into the base changes (fetch.sh deps,
# toolchain.sh): the tree is then remade
BASE_REV=8
BASE_STAMP="$UG_TAG $UGW_TAG $CHROMIUM_VERSION base$BASE_REV"

export PATH="$TOOLS/bin:$HOME/.cargo/bin:$PATH"
# Dawn's Go: the pinned toolchain only, never a downloaded one
export GOTOOLCHAIN=local
# cargo uses the pinned Rust, not the default rustup toolchain
export RUSTUP_TOOLCHAIN="$RUST_VERSION"
export LC_ALL=C
