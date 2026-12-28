#!/usr/bin/env bash
# Tests scripts/apt-install.sh with stand-ins for `sudo`, `apt-get` and `sed`. Run by CI's
# `scripts` job, and locally:
#
#   bash scripts/apt-install.test.sh
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/apt-install.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir "$work/bin"
# What was asked, a line each, and how the mirrors answer: SLOW names the ones that never do.
cat > "$work/bin/sudo" <<'SUDO'
#!/usr/bin/env bash
exec "$@"
SUDO
cat > "$work/bin/sed" <<'SED'
#!/usr/bin/env bash
echo "second mirror" >> "$ASKED"
SED
cat > "$work/bin/apt-get" <<'APT'
#!/usr/bin/env bash
mirror=first
if grep -q '^second mirror$' "$ASKED" 2> /dev/null; then mirror=second; fi
case "$*" in
  update) if [[ "$SLOW" == *"$mirror"* ]]; then sleep 30; fi; echo "update from the $mirror" >> "$ASKED" ;;
  *--download-only*) echo "fetch ${*: -2}" >> "$ASKED" ;;
  *) echo "install ${*: -2}" >> "$ASKED" ;;
esac
APT
chmod +x "$work/bin"/*

failures=0
export ASKED="$work/asked" SLOW=""

# expect <0|1> <case name> <what was asked, in order>
expect() {
  local want=$1 name=$2 asked=$3 got=0
  rm -f "$ASKED"
  out=$(PATH="$work/bin:$PATH" APT_LIMIT=1 bash "$script" one two 2>&1) || got=1
  told=$(paste -sd ',' "$ASKED" 2> /dev/null || true)
  if [ "$got" = "$want" ] && [ "$told" = "$asked" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: $got ($told), expected $want ($asked)"
    echo "$out" | sed 's/^/      /'
    failures=$((failures + 1))
  fi
}

expect 0 "the first mirror answers" "update from the first,fetch one two,install one two"
SLOW="first" expect 0 "the first is slow" "second mirror,update from the second,fetch one two,install one two"
SLOW="first second" expect 1 "both are" "second mirror"

[ "$failures" = 0 ] || { echo "$failures failed"; exit 1; }
