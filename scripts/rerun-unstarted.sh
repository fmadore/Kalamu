#!/usr/bin/env bash
# Runs a workflow run's jobs again when GitHub never found a machine for them
# (scripts/unstarted.sh), and touches no other run.
#
#   GH_REPO=owner/name bash scripts/rerun-unstarted.sh <run id> <attempt>
#
# Needs `gh` and `jq`, and a token that may read checks and write actions. Tested by
# scripts/rerun-unstarted.test.sh.
set -euo pipefail

run=$1
attempt=$2
: "${GH_REPO:?the repository, owner/name}"

if ! bash "$(dirname "$0")/unstarted.sh" "$run" "$attempt"; then
  exit 0
fi
gh api -X POST "repos/$GH_REPO/actions/runs/$run/rerun-failed-jobs" --silent
echo "Asked again: attempt $((attempt + 1))."
