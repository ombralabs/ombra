# Functions of the Linux patch pipeline: the Chromium tree is one git snapshot ("base"), every apply starts from it.
# Source it (needs bash 3.2+ and git).

_git() { git -c user.name=ombra -c user.email=ombra@localhost -c core.autocrlf=false -c gc.auto=0 "$@"; }

# snapshot_base <src> <stamp>: all of <src> except out/ into a git commit on branch base; no nested repositories.
snapshot_base() {
  local src=$1 stamp=$2
  rm -rf "$src/.git"
  find "$src" -name .git -not -path "$src/out/*" -prune -exec rm -rf {} +
  _git -C "$src" init -q
  printf '/out/\n' >> "$src/.git/info/exclude"
  # byte for byte as unpacked: info/attributes overrides the tree's own .gitattributes (eol, filters, encodings)
  printf '* -text !eol -ident !filter !working-tree-encoding\n' > "$src/.git/info/attributes"
  # -f: the tree's own .gitignore (and the toolchains it ignores) must not leave anything out of the base
  _git -C "$src" add -A -f -- . ':(exclude)out'
  _git -C "$src" commit -q --no-verify -m base
  _git -C "$src" branch -M base
  printf '%s\n' "$stamp" > "$src/.git/ombra-base"
}

# base_matches <src> <stamp>: 0 if the snapshot exists and was made for <stamp>.
base_matches() {
  _git -C "$1" rev-parse -q --verify base >/dev/null 2>&1 && [ "$(cat "$1/.git/ombra-base" 2>/dev/null)" = "$2" ]
}

# reset_tree <src>: back to base; only files a patch touched change (mtimes of the rest stay, so ninja keeps its work).
reset_tree() {
  # refresh first: a file whose mtime alone changed is compared by content and left alone
  _git -C "$1" update-index -q --refresh || true
  _git -C "$1" checkout -q -f base
  _git -C "$1" clean -ffdqx -e /out/
}

# apply_series <src> <series> <patch dir>: patch -p1 in order; the first failure names the patch and returns 1.
apply_series() {
  local src=$1 line p
  while IFS= read -r line; do
    p="${line%%#*}"; p="$(printf '%s' "$p" | tr -d '[:space:]')"
    [ -n "$p" ] || continue
    patch -p1 -s -d "$src" < "$3/$p" >&2 || { echo "PATCH FAILED: $p" >&2; return 1; }
  done < "$2"
}

# copy_crates <repo> <src>: crates/ombra-<x> (not grid) -> <src>/ombra/<x>/crate, where the patched tree has ombra/<x>.
copy_crates() {
  local c x f
  for c in "$1"/crates/ombra-*; do
    x="${c##*/ombra-}"
    { [ "$x" != grid ] && [ -d "$2/ombra/$x" ]; } || continue
    rm -rf "$2/ombra/$x/crate"; mkdir -p "$2/ombra/$x/crate"
    for f in Cargo.toml src data; do [ ! -e "$c/$f" ] || cp -R "$c/$f" "$2/ombra/$x/crate/"; done
  done
}
