#!/usr/bin/env bash
# The files that carry Kalamu's version must agree: package.json, src-tauri/tauri.conf.json (the
# installer's name and version), the workspace Cargo.toml (every crate's), CITATION.cff (the
# version a researcher cites, with its `date-released`) and README.md, whose *How to cite* gives
# the same reference twice, in words and in BibTeX. They move together at every release
# (docs/development.md#releases). Run by CI's `scripts` job on every change, and by release.yml
# before it builds a tag; locally, from anywhere in the repository:
#
#   bash scripts/check-version-files.sh            the five versions agree, the date is a date
#   bash scripts/check-version-files.sh --release  and the date is no later than today, and no
#                                                  more than 14 days before it
#
# release.yml passes --release for a final version not yet published: the date a researcher
# cites is then the week the release goes out, not the day an earlier version did. GNU `date`
# (Linux, Git Bash on Windows) or BSD `date` (macOS). VERSION_FILES_ROOT (another folder holding
# the same files) and TODAY (YYYY-MM-DD) are for scripts/check-version-files.test.sh.
set -euo pipefail

root="${VERSION_FILES_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
release=false
case "${1:-}" in
  '') ;;
  --release) release=true ;;
  *)
    echo "Usage: scripts/check-version-files.sh [--release]" >&2
    exit 2
    ;;
esac

fail() {
  if [ "${GITHUB_ACTIONS:-}" = true ]; then
    echo "::error file=$1::$2"
  else
    echo "$2" >&2
  fi
  exit 1
}

# A top-level `key: value` of CITATION.cff, its quotes removed; YAML written as this file is.
cff_value() {
  awk -v key="$1" '
    index($0, key ":") == 1 {
      value = substr($0, length(key) + 2)
      sub(/^[[:space:]]+/, "", value)
      sub(/[[:space:]]+(#.*)?$/, "", value)
      gsub(/^["\047]|["\047]$/, "", value)
      print value
      exit
    }' "$root/CITATION.cff"
}

# `day <YYYY-MM-DD> [days back]`: that day, or the one so many days before it, as YYYY-MM-DD;
# nothing for a text that is not a day of the calendar. Either `date` normalises 2026-02-30 to
# another day, so a caller compares what comes back with what it gave.
day() {
  local back=${2:-0}
  date -u -d "$1 - $back days" +%F 2> /dev/null ||
    date -u -j -v-"${back}"d -f %F "$1" +%F 2> /dev/null ||
    true
}

json_version() {
  # The first "version" key of the file: the top-level one in both package.json and
  # tauri.conf.json, which write it before any nested object.
  sed -n 's/^[[:space:]]*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$1" | head -n 1
}

for file in package.json src-tauri/tauri.conf.json Cargo.toml CITATION.cff README.md; do
  [ -f "$root/$file" ] || fail "$file" "$file is missing."
done

package=$(json_version "$root/package.json")
tauri=$(json_version "$root/src-tauri/tauri.conf.json")
# The first `version =` under [workspace.package], not a dependency's.
cargo=$(awk -F'"' '/^\[/ { in_package = /^\[workspace\.package\]/ } in_package && /^version[[:space:]]*=/ { print $2; exit }' "$root/Cargo.toml")
citation=$(cff_value version)
released=$(cff_value date-released)
# The versions the README's citation gives: `(Version 1.2.3)` in words, `version = {1.2.3}` in
# BibTeX. One left behind is the one shown.
readme=$(sed -n -e 's/.*(Version \([^)]*\)).*/\1/p' -e 's/^[[:space:]]*version[[:space:]]*=[[:space:]]*{\([^}]*\)}.*/\1/p' "$root/README.md" | sort -u)
if [ "$(wc -l <<< "$readme")" -gt 1 ]; then
  readme=$(grep -vxF -- "$package" <<< "$readme" | head -n 1)
fi

if [ -z "$package" ] || [ "$package" != "$tauri" ] || [ "$package" != "$cargo" ] || [ "$package" != "$citation" ] || [ "$package" != "$readme" ]; then
  fail package.json "The version files disagree: package.json says ${package:-nothing}, src-tauri/tauri.conf.json ${tauri:-nothing}, Cargo.toml ${cargo:-no [workspace.package] version}, CITATION.cff ${citation:-no version} and README.md ${readme:-no citation}. Move all five together, with CITATION.cff's date-released."
fi

if ! [[ "$released" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || [ "$(day "$released")" != "$released" ]; then
  fail CITATION.cff "CITATION.cff's date-released is \"$released\", not a date written YYYY-MM-DD."
fi

if [ "$release" = true ]; then
  today=${TODAY:-$(date -u +%F)}
  earliest=$(day "$today" 14)
  # ISO dates compare as text.
  if [[ "$released" > "$today" ]]; then
    fail CITATION.cff "CITATION.cff's date-released, $released, is after today ($today): set it to the day $package goes out."
  fi
  if [[ "$released" < "$earliest" ]]; then
    fail CITATION.cff "CITATION.cff's date-released, $released, is more than 14 days before today ($today): set it to the day $package goes out, in a documentation commit (the release gate allows one after the candidate)."
  fi
fi

echo "The version files agree: $package, released $released."
