#!/usr/bin/env bash
# Whether a workflow run failed only for want of machines, and will be asked for again.
#
#   GH_REPO=owner/name bash scripts/unstarted.sh <run id> <attempt> [most attempts]
#
# GitHub gives up on a job after about 15 minutes in the queue ("The job was not acquired by
# Runner of type hosted even after multiple attempts"), and the run fails without a line of it
# having run: Macs, mostly, when they are short. Such a run is asked for again
# (scripts/rerun-unstarted.sh), up to `most attempts` (6). Succeeds when this one is, and says of
# each job why or why not: only when every job that did not pass is one GitHub never gave a
# machine, or was skipped behind one. A test that failed is never run again, whatever else
# happened beside it. A job still running, such as the one that asks, says nothing either way.
#
# Needs `gh` and `jq`, and a token that may read actions and checks. Tested by
# scripts/rerun-unstarted.test.sh.
set -euo pipefail

run=$1
attempt=$2
most=${3:-6}
: "${GH_REPO:?the repository, owner/name}"

if [ "$attempt" -ge "$most" ]; then
  echo "Attempt $attempt of $most: left as it is."
  exit 1
fi

# One line per job of this attempt that ended without passing and was not skipped: its id, how
# many steps it began, its name.
jobs=$(gh api "repos/$GH_REPO/actions/runs/$run/attempts/$attempt/jobs?per_page=100" --jq '
  .jobs[]
  | select(.conclusion != null and .conclusion != "success" and .conclusion != "skipped"
      and .conclusion != "neutral")
  | "\(.id)\t\(.steps | length)\t\(.name)"')
if [ -z "$jobs" ]; then
  echo "Nothing failed."
  exit 1
fi

while IFS=$'\t' read -r id steps name; do
  said=""
  if [ "$steps" -eq 0 ]; then
    said=$(gh api "repos/$GH_REPO/check-runs/$id/annotations" --jq '.[].message')
  fi
  if ! grep -qF 'was not acquired by Runner' <<< "$said"; then
    echo "\"$name\" ran, or was stopped, and did not pass: the run is left to be read."
    exit 1
  fi
  echo "\"$name\" was never given a machine."
done <<< "$jobs"
