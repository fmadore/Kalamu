#!/usr/bin/env bash
# Runs a workflow run's jobs again when GitHub never found a machine for them.
#
#   GH_REPO=owner/name bash scripts/rerun-unstarted.sh <run id> <attempt> [most attempts]
#
# GitHub gives up on a job after about 15 minutes in the queue ("The job was not acquired by
# Runner of type hosted even after multiple attempts"), and the run fails without a line of it
# having run: Macs, mostly, when they are short. Such a run is asked again, up to `most attempts`
# (6), and only when every job that did not pass is one of these or was skipped behind one: a
# test that failed is never run again here, whatever else happened beside it.
#
# Needs `gh` and `jq`, and a token that may read checks and write actions. Tested by
# scripts/rerun-unstarted.test.sh.
set -euo pipefail

run=$1
attempt=$2
most=${3:-6}
: "${GH_REPO:?the repository, owner/name}"

if [ "$attempt" -ge "$most" ]; then
  echo "Attempt $attempt of $most: left as it is."
  exit 0
fi

# One line per job of this attempt that neither passed nor was skipped: its id, how many steps
# it began, its name.
jobs=$(gh api "repos/$GH_REPO/actions/runs/$run/attempts/$attempt/jobs?per_page=100" --jq '
  .jobs[]
  | select(.conclusion != "success" and .conclusion != "skipped" and .conclusion != "neutral")
  | "\(.id)\t\(.steps | length)\t\(.name)"')
if [ -z "$jobs" ]; then
  echo "Nothing failed."
  exit 0
fi

while IFS=$'\t' read -r id steps name; do
  said=""
  if [ "$steps" -eq 0 ]; then
    said=$(gh api "repos/$GH_REPO/check-runs/$id/annotations" --jq '.[].message')
  fi
  if ! grep -qF 'was not acquired by Runner' <<< "$said"; then
    echo "\"$name\" ran, or was stopped, and did not pass: the run is left to be read."
    exit 0
  fi
  echo "\"$name\" was never given a machine."
done <<< "$jobs"

gh api -X POST "repos/$GH_REPO/actions/runs/$run/rerun-failed-jobs" --silent
echo "Asked again: attempt $((attempt + 1)) of $most."
