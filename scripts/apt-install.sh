#!/usr/bin/env bash
# Installs Ubuntu packages on a runner without waiting on a slow mirror.
#
#   bash scripts/apt-install.sh <package>…
#
# Ubuntu's mirror can be very slow: what takes 30 seconds as a rule took 11.7 minutes once (#586).
# Each try at fetching the packages is given four minutes (`APT_LIMIT`, in seconds), and the
# second leaves the image's first mirror for the next. Only the fetching is stopped: a package half
# installed would be left to repair.
#
# Tested by scripts/apt-install.test.sh.
set -euo pipefail

limit=${APT_LIMIT:-240}

# `timeout` runs under sudo so that it can end the apt it started.
fetch() {
  sudo timeout "$limit" sh -c '
    apt-get update &&
      apt-get install -y --no-install-recommends --download-only "$@"' fetch "$@"
}

if ! fetch "$@"; then
  echo "::warning::Ubuntu's mirror was slow or refused: trying the next one."
  sudo sed -i '/azure\.archive/d' /etc/apt/apt-mirrors.txt || true
  fetch "$@"
fi
sudo apt-get install -y --no-install-recommends "$@"
