#!/usr/bin/env bash
# Tests scripts/already-passed.sh with a stand-in for `gh` that answers from files. Run by CI's
# `scripts` job, and locally (it needs `jq`):
#
#   bash scripts/already-passed.test.sh
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/already-passed.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

mkdir "$work/bin"
cat > "$work/bin/gh" <<'GH'
#!/usr/bin/env bash
# gh api <path> [--jq <filter>]: a path without a file is one GitHub refuses.
path=$2
filter=${4:-.}
case "$path" in
  */pulls) file=pulls.json ;;
  */check-runs\?*)
    [[ "$path" == *"check_name=rust%20(macos-latest)"* || "$path" == *"check_name=rust%20%28macos-latest%29"* ]] ||
      { echo "asked for another check: $path" >&2; exit 1; }
    commit=${path#*/commits/}
    file="checks-${commit%%/*}.json"
    ;;
  */git/commits/*) file="commit-${path##*/}.json" ;;
esac
[ -f "$ANSWERS/$file" ] || { echo "HTTP 404" >&2; exit 1; }
jq -r "$filter" "$ANSWERS/$file"
GH
chmod +x "$work/bin/gh"

failures=0
export GH_REPO=owner/name ANSWERS="$work/answers"

# What a case starts from: pull request 7, whose last commit `last` was merged as `merged`, with
# the same files, and passed on the Mac.
merged_well() {
  rm -rf "$ANSWERS" && mkdir "$ANSWERS"
  echo '[{"number":7,"merged_at":"2026-12-27T18:13:28Z","merge_commit_sha":"merged","head":{"sha":"last"}}]' \
    > "$ANSWERS/pulls.json"
  echo '{"tree":{"sha":"files"}}' | tee "$ANSWERS/commit-merged.json" > "$ANSWERS/commit-last.json"
  mac success github-actions
}

# mac <conclusion> <app>: how the Mac's job ended on the pull request's last commit.
mac() {
  echo "{\"check_runs\":[{\"name\":\"rust (macos-latest)\",\"conclusion\":$(jq -n --arg c "$1" 'if $c == "" then null else $c end'),\"app\":{\"slug\":\"$2\"}}]}" \
    > "$ANSWERS/checks-last.json"
}

# expect <passed|runs> <case name>
expect() {
  local want=$1 name=$2 got=passed
  out=$(PATH="$work/bin:$PATH" bash "$script" merged "rust (macos-latest)" 2>&1) || got=runs
  if [ "$got" = "$want" ]; then
    echo "ok   $name"
  else
    echo "FAIL $name: $got, expected $want"
    echo "$out" | sed 's/^/      /'
    failures=$((failures + 1))
  fi
}

merged_well
expect passed "the same files, passed on the pull request"

merged_well
echo '{"tree":{"sha":"others"}}' > "$ANSWERS/commit-last.json"
expect runs "main had moved since"

merged_well
mac failure github-actions
expect runs "merged although it had failed"

merged_well
mac "" github-actions
expect runs "merged before it had ended"

merged_well
echo '{"check_runs":[]}' > "$ANSWERS/checks-last.json"
expect runs "never asked for on the pull request"

merged_well
mac success someone-else
expect runs "a check of that name from elsewhere"

merged_well
echo '[]' > "$ANSWERS/pulls.json"
expect runs "pushed without a pull request"

merged_well
echo '[{"number":8,"merged_at":null,"merge_commit_sha":"merged","head":{"sha":"last"}}]' > "$ANSWERS/pulls.json"
expect runs "a pull request still open"

merged_well
rm "$ANSWERS/pulls.json"
expect runs "GitHub does not say which pull request"

merged_well
rm "$ANSWERS/checks-last.json"
expect runs "GitHub does not say how it ended"

[ "$failures" = 0 ] || { echo "$failures failed"; exit 1; }
