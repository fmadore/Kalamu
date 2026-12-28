#!/usr/bin/env bash
# Whether a job has already passed on the very files of a commit of `main`: on the pull request
# that brought it there.
#
#   GH_REPO=owner/name bash scripts/already-passed.sh <commit> <job name>
#
# Succeeds only when it has: the commit is the one a pull request was merged as, that pull
# request's last commit holds the same files (one tree), and the job passed on it. Anything else,
# GitHub not answering included, is a no, and the job runs.
#
# Needs `gh` and `jq`, and a token that may read checks, contents and pull requests. Tested by
# scripts/already-passed.test.sh.
set -euo pipefail

commit=$1
job=$2
: "${GH_REPO:?the repository, owner/name}"

no() {
  echo "$1 \"$job\" runs."
  exit 1
}

pulls=$(gh api "repos/$GH_REPO/commits/$commit/pulls") || no "The pull request could not be read."
IFS=$'\t' read -r number head < <(jq -r --arg commit "$commit" '
  [.[] | select(.merged_at != null and .merge_commit_sha == $commit)][0] // empty
  | [.number, .head.sha] | @tsv' <<< "$pulls") || no "No pull request brought $commit."

files() { gh api "repos/$GH_REPO/git/commits/$1" --jq .tree.sha; }
here=$(files "$commit") || no "The files of $commit could not be read."
there=$(files "$head") || no "The files of #$number could not be read."
[ "$here" = "$there" ] || no "#$number held other files than $commit."

named=$(jq -rn --arg job "$job" '$job | @uri')
checks=$(gh api "repos/$GH_REPO/commits/$head/check-runs?check_name=$named&per_page=100") ||
  no "The checks of #$number could not be read."
jq -e --arg job "$job" '
  any(.check_runs[]; .name == $job and .conclusion == "success" and .app.slug == "github-actions")
  ' <<< "$checks" > /dev/null || no "It has not passed on #$number."
echo "\"$job\" passed on #$number, which holds the same files."
