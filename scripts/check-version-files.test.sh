#!/usr/bin/env bash
# Tests scripts/check-version-files.sh against copies of the five version files, changed one way
# per case, in a temporary folder removed afterwards. Run by CI's `scripts` job, and locally (Git
# Bash on Windows too):
#
#   bash scripts/check-version-files.test.sh
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
check="$here/check-version-files.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

failures=0
cases=0

# A folder holding the five files as a release writes them. The README's two versions are the
# package's, unless a seventh argument, and an eighth, give others.
files() {
  root="$work/$1"
  mkdir -p "$root/src-tauri"
  printf '{\n\t"name": "kalamu",\n\t"version": "%s",\n\t"dependencies": { "x": { "version": "9.9.9" } }\n}\n' "$2" > "$root/package.json"
  printf '{\n  "productName": "Kalamu",\n  "version": "%s"\n}\n' "$3" > "$root/src-tauri/tauri.conf.json"
  printf '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "%s"\nedition = "2024"\n\n[workspace.dependencies]\nserde = { version = "1" }\n' "$4" > "$root/Cargo.toml"
  printf 'cff-version: 1.2.0\ntitle: Kalamu\nversion: %s\ndate-released: %s\n' "$5" "$6" > "$root/CITATION.cff"
  printf '# Kalamu\n\n> Madore, F. (2026). *Kalamu* (Version %s) [Computer software].\n\n```bibtex\n@software{madore_kalamu,\n  version = {%s},\n}\n```\n' "${7:-$2}" "${8:-${7:-$2}}" > "$root/README.md"
}

# expect <exit code> <case name> <today> [--release] [text the output must contain]
expect() {
  local want=$1 name=$2 today=$3 flag=$4 needle=${5:-} got out
  cases=$((cases + 1))
  set +e
  # shellcheck disable=SC2086 # an empty flag is no argument
  out=$(env -u GITHUB_ACTIONS VERSION_FILES_ROOT="$root" TODAY="$today" bash "$check" $flag 2>&1)
  got=$?
  set -e
  if [ "$got" != "$want" ]; then
    echo "FAIL $name: exit $got, expected $want"
    echo "$out" | sed 's/^/      /'
    failures=$((failures + 1))
  elif [ -n "$needle" ] && ! grep -qF -- "$needle" <<< "$out"; then
    echo "FAIL $name: the output lacks \"$needle\""
    echo "$out" | sed 's/^/      /'
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

files agree 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"2026-12-10"'
expect 0 "five files of one version agree" 2026-12-10 '' "agree: 1.12.0, released 2026-12-10"
expect 0 "a release on its day passes" 2026-12-10 --release
expect 0 "a release two weeks after its date passes" 2026-12-24 --release

files unquoted 1.12.0 1.12.0 1.12.0 1.12.0 2026-12-10
expect 0 "CITATION.cff's values may go unquoted" 2026-12-10 ''

files citation-behind 1.12.0 1.12.0 1.12.0 '"1.11.0"' '"2026-11-27"'
expect 1 "CITATION.cff left at the last version fails" 2026-12-10 '' "CITATION.cff 1.11.0"

files cargo-behind 1.12.0 1.12.0 1.11.0 '"1.12.0"' '"2026-12-10"'
expect 1 "Cargo.toml left behind fails" 2026-12-10 '' "Cargo.toml 1.11.0"

files tauri-behind 1.12.0 1.11.0 1.12.0 '"1.12.0"' '"2026-12-10"'
expect 1 "tauri.conf.json left behind fails" 2026-12-10 '' "src-tauri/tauri.conf.json 1.11.0"

files readme-behind 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"2026-12-10"' 1.11.0
expect 1 "the README's citation left behind fails" 2026-12-10 '' "README.md 1.11.0"

files bibtex-behind 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"2026-12-10"' 1.12.0 1.11.0
expect 1 "one of its two versions left behind fails" 2026-12-10 '' "README.md 1.11.0"

files no-date 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"December 2026"'
expect 1 "a date-released that is no date fails" 2026-12-10 '' "not a date"

files impossible-date 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"2026-02-30"'
expect 1 "a day the calendar lacks fails" 2026-12-10 '' "not a date"

files stale-date 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"2026-11-27"'
expect 0 "an old date passes a pull request" 2026-12-20 ''
expect 1 "an old date stops a release" 2026-12-20 --release "more than 14 days before today"

files future-date 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"2026-12-31"'
expect 1 "a date after today stops a release" 2026-12-20 --release "after today"

files missing 1.12.0 1.12.0 1.12.0 '"1.12.0"' '"2026-12-10"'
rm "$root/CITATION.cff"
expect 1 "a missing CITATION.cff fails" 2026-12-10 '' "CITATION.cff is missing"

echo
if [ "$failures" -gt 0 ]; then
  echo "$failures of $cases cases failed."
  exit 1
fi
echo "All $cases cases passed."
