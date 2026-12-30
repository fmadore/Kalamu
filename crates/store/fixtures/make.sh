#!/bin/sh
# Makes the job databases in this folder, each written by an earlier release's own store crate,
# which the store's tests migrate to the current schema and read back (`src/tests/fixtures.rs`).
#
#   sh crates/store/fixtures/make.sh v1.11.0 [more tags…]
#
# Run from the repository's root, in Git Bash on Windows or a shell on macOS, with the Rust that
# `rust-toolchain.toml` names on the PATH. For each tag, the release's `crates/core` and
# `crates/store` are taken out of git into a scratch folder (nothing is checked out here), made
# a workspace of their own, `generator.rs` is appended to the release's store tests, and that
# one test writes `jobs-<version>.sqlite` here. The store builds without the Whisper or
# Tesseract environment. The scratch folder is deleted afterwards; set KALAMU_FIXTURE_WORK to
# keep it elsewhere; outside the repository `rust-toolchain.toml` no longer applies there, so
# name the toolchain too (`RUSTUP_TOOLCHAIN=1.101.0`).
#
# A fixture is added for each release that changed the schema (`src/migrations.rs`) or what a
# stored record holds (the types in `crates/core` the store writes as JSON). Patch releases
# that changed neither need none. Then add its version to `FIXTURES` in `src/tests/fixtures.rs`.
set -eu

root=$(pwd)
here="$root/crates/store/fixtures"
[ -f "$here/generator.rs" ] || { echo "run from the repository's root" >&2; exit 1; }
work=${KALAMU_FIXTURE_WORK:-"$root/target/fixture-work"}
mkdir -p "$work"
# One target folder for every tag, so their dependencies are built once.
export CARGO_TARGET_DIR="$work/target"
# An old release built by a newer Rust: its warnings stay warnings.
export RUSTFLAGS="--cap-lints warn"

for tag in "$@"; do
    version=${tag#v}
    src="$work/kalamu-$version"
    rm -rf "$src"
    mkdir -p "$src"
    git archive "$tag" Cargo.toml Cargo.lock crates/core crates/store \
        | tar -x -C "$src"
    # The two crates alone, as a workspace.
    sed -i.bak \
        -e 's|^members = .*|members = ["crates/core", "crates/store"]|' \
        -e 's|^default-members = .*|default-members = ["crates/core", "crates/store"]|' \
        "$src/Cargo.toml"
    # The generator's lines an earlier release cannot compile are left out: each pair of
    # markers with what tells that the release has what they write.
    drop=''
    grep -q 'pub read_on' "$src/crates/core/src/result.rs" \
        || drop="$drop -e /READ-ON-BEGIN/,/READ-ON-END/d"
    [ -f "$src/crates/store/src/memos.rs" ] \
        || drop="$drop -e /RECORDS-1.15-BEGIN/,/RECORDS-1.15-END/d"
    grep -q 'pub with_page' "$src/crates/core/src/setup.rs" \
        || drop="$drop -e /WITH-PAGE-BEGIN/,/WITH-PAGE-END/d"
    [ -f "$src/crates/core/src/decision.rs" ] \
        || drop="$drop -e /DECISIONS-BEGIN/,/DECISIONS-END/d"
    [ -f "$src/crates/core/src/reference.rs" ] \
        || drop="$drop -e /RECORDS-2.3-BEGIN/,/RECORDS-2.3-END/d"
    [ -f "$src/crates/core/src/handoff.rs" ] \
        || drop="$drop -e /RECORDS-2.4-BEGIN/,/RECORDS-2.4-END/d"
    if [ -f "$src/crates/store/src/tests/projects.rs" ]; then
        test=tests::projects::write_fixture
        into="$src/crates/store/src/tests/projects.rs"
    else
        drop="$drop -e /PROJECTS-BEGIN/,/PROJECTS-END/d"
        test=tests::write_fixture
        into="$src/crates/store/src/tests.rs"
    fi
    # shellcheck disable=SC2086 # the expressions are separate words on purpose
    sed $drop -e b "$here/generator.rs" >> "$into"
    out="$here/jobs-$version.sqlite"
    (cd "$src" && KALAMU_FIXTURE_OUT="$out" cargo test -p kalamu-store --lib \
        -- --ignored --exact "$test")
    [ -f "$out" ] || { echo "no fixture written for $tag" >&2; exit 1; }
    echo "wrote $out"
    rm -rf "$src"
done
if [ -z "${KALAMU_FIXTURE_WORK:-}" ]; then
    rm -rf "$work"
fi
