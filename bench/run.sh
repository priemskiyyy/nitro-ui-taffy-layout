#!/usr/bin/env bash
# Runs every scenario on every engine, interleaved and in a new order each round, so a busy moment on
# the machine doesn't land on one engine. Prints JSON lines; bench/report.mjs turns them into a table.
#
#   bench/run.sh [rounds] > bench/results/<name>.jsonl
set -euo pipefail
cd "$(dirname "$0")/build"
rounds=${1:-3}
scenarios=(feed-10 feed-100 feed-1000 grid-1000 grid-10000 deep-8 deep-12 chain-200 chain-1000)
for round in $(seq "$rounds"); do
  for scenario in "${scenarios[@]}"; do
    for engine in $(printf '%s\n' yoga starlight taffy | sort -R); do
      ./bench-"$engine" "$scenario" | sed "s/^{/{\"round\":$round,/"
    done
  done
  echo "round $round done" >&2
done
