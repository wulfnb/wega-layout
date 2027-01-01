#!/bin/sh
# Fuzz one target: fuzz/run.sh TARGET [SECONDS]
# A panic, a hang (over 10 s for one input) or more than 2 GB of memory is a failure; the
# input is written to fuzz/artifacts/TARGET. New inputs collect in fuzz/corpus/TARGET.
set -eu
cd "$(dirname "$0")/.."
target=$1
mkdir -p "fuzz/corpus/$target"
toolchain=$(cat fuzz/nightly)
# The prebuilt cargo-fuzz is a musl program and would build for musl, which has no sanitizer.
host=$(rustc "+$toolchain" -vV | sed -n 's/^host: //p')
exec cargo "+$toolchain" fuzz run --target "$host" "$target" "fuzz/corpus/$target" "fuzz/seeds/$target" -- \
  -max_total_time="${2:-600}" -timeout=10 -rss_limit_mb=2048 -max_len=16384 -print_final_stats=1
