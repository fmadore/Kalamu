#!/usr/bin/env bash
# Tests scripts/rerun-unstarted.sh, and the rule it asks (scripts/unstarted.sh), with a stand-in
# for `gh` that answers from files. Run by CI's `scripts` job, and locally (it needs `jq`):
#
#   bash scripts/rerun-unstarted.test.sh
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/rerun-unstarted.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir "$work/bin"
cat > "$work/bin/gh" <<'GH'
#!/usr/bin/env bash
# gh api [-X POST] <path> [--jq <filter>] [--silent]
shift
if [ "$1" = -X ]; then
  echo "$3" >> "$ANSWERS/asked"
  exit 0
fi
path=$1
filter=$3
case "$path" in
  */jobs*) jq -r "$filter" "$ANSWERS/jobs.json" ;;
  */check-runs/*) id=${path#*/check-runs/}; jq -r "$filter" "$ANSWERS/${id%%/*}.json" ;;
esac
GH
chmod +x "$work/bin/gh"

failures=0
export GH_REPO=owner/name ANSWERS="$work/answers"

never='[{"message":"The job was not acquired by Runner of type hosted even after multiple attempts"},{"message":"Due to capacity constraints"}]'
mac='{"id":1,"name":"rust (macos-latest)","conclusion":"cancelled","steps":[]}'
passed='{"id":2,"name":"frontend","conclusion":"success","steps":[{"name":"x"}]}'
behind='{"id":3,"name":"Disk image","conclusion":"skipped","steps":[]}'
broken='{"id":4,"name":"rust (ubuntu)","conclusion":"failure","steps":[{"name":"cargo test"}]}'
stopped='{"id":5,"name":"webkit","conclusion":"cancelled","steps":[]}'
asking='{"id":6,"name":"report","conclusion":null,"steps":[{"name":"Open, update or close"}]}'

# expect <again|left> <case name> <attempt> <jobs…>
expect() {
  local want=$1 name=$2 attempt=$3 got=left
  shift 3
  rm -rf "$ANSWERS" && mkdir "$ANSWERS"
  (IFS=,; echo "{\"jobs\":[$*]}") > "$ANSWERS/jobs.json"
  echo "$never" > "$ANSWERS/1.json"
  echo '[]' > "$ANSWERS/5.json"
  out=$(PATH="$work/bin:$PATH" bash "$script" 42 "$attempt" 2>&1) || { echo "$out"; got=error; }
  if [ -f "$ANSWERS/asked" ]; then got=again; fi
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: $got, expected $want"
    echo "$out" | sed 's/^/      /'
    failures=$((failures + 1))
  fi
}

expect again "a Mac never given" 1 "$mac" "$passed"
expect again "with the jobs behind it skipped" 5 "$passed" "$mac" "$behind"
expect left "at the last attempt" 6 "$mac"
expect left "a test failed beside it" 1 "$mac" "$broken"
expect left "a job stopped by a newer push" 1 "$mac" "$stopped"
expect left "everything passed" 1 "$passed" "$behind"
# The live check's report asks from within the run it asks about.
expect again "asked by a job of the run itself" 1 "$passed" "$mac" "$asking"
expect left "a test failed, asked from within" 1 "$broken" "$asking"

[ "$failures" = 0 ] || { echo "$failures failed"; exit 1; }
