#!/usr/bin/env bash
# Chromium's own toolchain into the source tree (clang/lld, Rust, bullseye sysroot, Node) and gn into $TOOLS/bin.
# Runs before the base snapshot, so a tree reset never deletes them. No install-build-deps: host-setup.sh did that.
set -euo pipefail
source "$(dirname "$0")/env.sh"
[ -d "$SRC" ] || die "no source tree $SRC (fetch.sh)"
cd "$SRC"

# target_os win in a .gclient beside src makes update.py add the Windows runtime (clang_rt.*.lib) the cross build links
printf 'solutions = []\ntarget_os = ["win"]\n' > ../.gclient
python3 tools/clang/scripts/update.py
python3 tools/rust/update_rust.py
# V8 metagen needs Rust's matching libclang/bindings and the native formatter.
# Chromium DEPS provides the canonical GCS objects and SHA256 for both.
python3 - <<'PY'
import ast
import hashlib
import io
from pathlib import Path
import tarfile
import urllib.request

tree = ast.parse(Path("DEPS").read_text())
deps = next(node.value for node in tree.body if isinstance(node, ast.Assign)
            and any(isinstance(target, ast.Name) and target.id == "deps" for target in node.targets))
entries = {key.value: value for key, value in zip(deps.keys, deps.values) if isinstance(key, ast.Constant)}
for name in ("src/third_party/llvm-libclang", "src/buildtools/linux64-format"):
    dep = ast.literal_eval(entries[name])
    objects = [obj for obj in dep["objects"] if name.endswith("linux64-format") or obj["object_name"].startswith("Linux_x64/")]
    if len(objects) != 1:
        raise SystemExit(f"{name}: expected exactly one Linux x64 DEPS object")
    obj = objects[0]
    url = f'https://storage.googleapis.com/{dep["bucket"]}/{obj["object_name"]}'
    data = urllib.request.urlopen(url, timeout=60).read()
    if hashlib.sha256(data).hexdigest() != obj["sha256sum"]:
        raise SystemExit(f"{name}: download differs from Chromium DEPS SHA256")
    dest = Path(name.removeprefix("src/"))
    dest.mkdir(parents=True, exist_ok=True)
    if "output_file" in obj:
        output = dest / obj["output_file"]
        output.write_bytes(data)
        output.chmod(0o755)
    else:
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:xz") as archive:
            archive.extractall(dest, filter="data")
PY
python3 build/linux/sysroot_scripts/install-sysroot.py --arch=amd64
# update_node_binaries is a shell script, not python
chmod +x third_party/node/update_node_binaries
third_party/node/update_node_binaries

# Native actions need Linux's compiler; the overlay also needs Windows's declarations.
grep -qF "'$TYPESCRIPT_CIPD_VERSION'" DEPS || die "TypeScript pin differs from Chromium DEPS"
for package in "linux-amd64:$TYPESCRIPT_LINUX_SHA256" "windows-amd64:$TYPESCRIPT_WINDOWS_SHA256"; do
  ts_arch=${package%%:*}; ts_sha=${package#*:}
  z=$(mktemp)
  curl -fsSL -o "$z" "https://chrome-infra-packages.appspot.com/dl/chromium/third_party/typescript/$ts_arch/+/$TYPESCRIPT_CIPD_VERSION"
  echo "$ts_sha  $z" | sha256sum -c --status - || { rm -f "$z"; die "$ts_arch TypeScript package sha256 differs from pins.env"; }
  ts=third_party/typescript/$ts_arch/src
  mkdir -p "$ts"; unzip -oq "$z" -d "$ts" -x '.cipdpkg/*'; rm -f "$z"
done

# devtools-frontend bundles with esbuild, a CIPD dependency the tarball lacks: the version its DEPS names, as pinned
esb=third_party/devtools-frontend/src/third_party/esbuild
v=$(sed -n "/'third_party\/esbuild'/,/'version'/ s/.*'version': *'\([^']*\)'.*/\1/p" third_party/devtools-frontend/src/DEPS)
[ "$v" = "$ESBUILD_CIPD_VERSION" ] || die "devtools DEPS wants esbuild '$v', pins.env has '$ESBUILD_CIPD_VERSION' — update the pin"
z=$(mktemp)
curl -fsSL -o "$z" "https://chrome-infra-packages.appspot.com/dl/infra/3pp/tools/esbuild/linux-amd64/+/$ESBUILD_CIPD_VERSION"
echo "$ESBUILD_SHA256  $z" | sha256sum -c --status - || { rm -f "$z"; die "esbuild package sha256 differs from pins.env"; }
mkdir -p "$esb" && unzip -oq "$z" esbuild -d "$esb" && chmod 755 "$esb/esbuild"; rm -f "$z"

# Dawn generates tint sources at build time with Go, a CIPD dependency of its DEPS: the pinned toolchain (the
# generator uses no external modules; the build runs it with GOPROXY=off)
v=$(sed -n "s/.*'dawn_go_version': *'\([^']*\)'.*/\1/p" third_party/dawn/DEPS)
[ "$v" = "$GO_CIPD_VERSION" ] || die "dawn DEPS wants Go '$v', pins.env has '$GO_CIPD_VERSION' — update the pin"
z=$(mktemp)
curl -fsSL -o "$z" "https://chrome-infra-packages.appspot.com/dl/infra/3pp/tools/go/linux-amd64/+/$GO_CIPD_VERSION"
echo "$GO_SHA256  $z" | sha256sum -c --status - || { rm -f "$z"; die "Go package sha256 differs from pins.env"; }
go=third_party/dawn/tools/golang/linux-amd64
rm -rf "$go"; mkdir -p "$go" && unzip -q "$z" -d "$go" -x '.cipdpkg/*'; rm -f "$z"

# Windows resources compile with Chromium's rc (rc.py), a Google Storage file of the rc_linux hook the tarball lacks
v=$(cat build/toolchain/win/rc/linux64/rc.sha1)
[ "$v" = "$RC_SHA1" ] || die "the tree wants rc '$v', pins.env has '$RC_SHA1' — update the pin"
z=$(mktemp)
curl -fsSL -o "$z" "https://storage.googleapis.com/chromium-browser-clang/rc/$RC_SHA1"
echo "$RC_SHA256  $z" | sha256sum -c --status - || { rm -f "$z"; die "rc sha256 differs from pins.env"; }
install -m 755 "$z" build/toolchain/win/rc/linux64/rc; rm -f "$z"

# blink runs gperf from a CIPD path on Linux hosts (scripts.gni, not a gn arg): the system one (install-build-deps)
command -v gperf >/dev/null || die "gperf missing (host-setup.sh)"
mkdir -p third_party/gperf/cipd/bin && ln -sfn "$(command -v gperf)" third_party/gperf/cipd/bin/gperf

# The full verified archive carries GN; never reuse a different milestone's installed binary.
if [ -x buildtools/linux64/gn ]; then
  install -D buildtools/linux64/gn "$TOOLS/bin/gn"
elif [ ! -x "$TOOLS/bin/gn" ] || [ "$(cat "$TOOLS/gn-version" 2>/dev/null)" != "$CHROMIUM_VERSION" ]; then
  tc="$SRC/third_party/llvm-build/Release+Asserts/bin"
  CC="$tc/clang" CXX="$tc/clang++" AR="$tc/llvm-ar" nice -n 10 python3 tools/gn/bootstrap/bootstrap.py --skip-generate-buildfiles --jobs 8
  gn="$(find out -type f -name gn -perm -u+x | head -1)"
  [ -n "$gn" ] || die "gn bootstrap produced no binary"
  install -D "$gn" "$TOOLS/bin/gn"
fi
printf '%s\n' "$CHROMIUM_VERSION" > "$TOOLS/gn-version"
echo "toolchain: clang, rust, sysroot, node in $SRC; $("$TOOLS/bin/gn" --version)"
