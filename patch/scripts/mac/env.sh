# Shared environment for the macOS pipeline. Source it from the other scripts; do not run it.
OMBRA_REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CHROMIUM_ROOT="${CHROMIUM_ROOT:-$HOME/chromium}"
SRC="$CHROMIUM_ROOT/src"
OMBRA_WORK="${OMBRA_WORK:-$CHROMIUM_ROOT/ombra-work}"
UG_DIR="$OMBRA_WORK/ungoogled-chromium"
UGW_DIR="$OMBRA_WORK/ungoogled-chromium-windows"

die() { echo "ERROR: $*" >&2; exit 1; }

# The pipeline talks to chromium.googlesource.com, storage.googleapis.com and GitHub directly:
# a proxy inherited from the caller (e.g. a tool launched with HTTPS_PROXY set) made every
# download crawl at a few hundred KB/s. Set OMBRA_KEEP_PROXY=1 to keep the caller's proxy.
if [ -z "${OMBRA_KEEP_PROXY:-}" ]; then
  unset HTTP_PROXY HTTPS_PROXY ALL_PROXY http_proxy https_proxy all_proxy
fi

# Versions live in exactly two places: UPSTREAM_REVISION and config/pins.env.
CHROMIUM_VERSION="$(tr -d '[:space:]' < "$OMBRA_REPO/UPSTREAM_REVISION")"
. "$OMBRA_REPO/config/pins.env"
[ -n "$CHROMIUM_VERSION" ] && [ -n "$UG_TAG" ] && [ -n "$UGW_TAG" ] \
  || die "cannot read pins from UPSTREAM_REVISION / config/pins.env"

[ -d "$CHROMIUM_ROOT/depot_tools" ] || die "$CHROMIUM_ROOT/depot_tools not found (set CHROMIUM_ROOT)"
export PATH="$CHROMIUM_ROOT/depot_tools:$PATH"
export DEPOT_TOOLS_UPDATE=0
PY="$SRC/third_party/cpython3/host/bin/python3"
if [ ! -x "$PY" ]; then
  PY="$CHROMIUM_ROOT/depot_tools/$(cat "$CHROMIUM_ROOT/depot_tools/python3_bin_reldir.txt")/python3"
fi
[ ! -x "$PY" ] || export PATH="$(dirname "$PY"):$PATH"

# ungoogled's patches.py, verify_patches.py and quilt all need GNU patch; macOS ships BSD patch.
require_gnu_patch() {
  local gnubin
  gnubin="$(brew --prefix gpatch 2>/dev/null)/libexec/gnubin"
  [ -x "$gnubin/patch" ] || die "GNU patch not found — run: brew install gpatch quilt"
  export PATH="$gnubin:$PATH"
  export PATCH_BIN="$gnubin/patch"   # ungoogled's patches.py prefers this over PATH
  patch --version | head -1 | grep -q "GNU patch" || die "'patch' on PATH is not GNU patch"
  command -v quilt >/dev/null || die "quilt not found — run: brew install quilt"
}
