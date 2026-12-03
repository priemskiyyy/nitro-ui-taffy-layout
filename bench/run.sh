#!/usr/bin/env bash
# Runs every screen on every engine, and prints JSON lines that bench/report.mjs turns into tables.
#
# Each round runs the engines in a new order, so a busy moment on the machine doesn't land on one of
# them. Text is measured twice: with CoreText, as an app measures it, and with a fixed width per
# character, which leaves only the layout. The null engine does no layout at all: it's what the
# harness costs by itself. After the rounds, each engine's memory is recorded once per screen.
#
#   bench/build.sh && bench/run.sh [rounds] [seconds per operation] > bench/results/<name>.jsonl
set -euo pipefail
cd "$(dirname "$0")/build"
command -v rustc > /dev/null || source "$HOME/.cargo/env"
rounds=${1:-3}
seconds=${2:-0.5}
engines=(yoga starlight taffy null)
texts=(coretext fake)
read -r -a screens <<< "$(./bench-yoga --list | cut -f1 | tr '\n' ' ')"

# Where the numbers come from. A laptop on battery may run slower, so its power source is recorded too.
commit=$(git -C .. rev-parse --short HEAD)
git -C .. diff --quiet HEAD || commit="$commit+changes"
power=$(pmset -g batt | head -1 | sed -E "s/.*'(.*)'.*/\1/")
printf '{"meta":{"machine":"%s","model":"%s","cores":%s,"memory_gb":%s,"os":"%s %s","power":"%s","rustc":"%s","clang":"%s","commit":"%s","date":"%s","rounds":%s,"seconds":%s}}\n' \
  "$(sysctl -n machdep.cpu.brand_string)" "$(sysctl -n hw.model)" "$(sysctl -n hw.ncpu)" \
  "$(($(sysctl -n hw.memsize) / 1073741824))" "$(sw_vers -productName)" "$(sw_vers -productVersion)" \
  "$power" "$(rustc --version | cut -d' ' -f2)" "$(clang --version | head -1 | sed -E 's/.*version ([^ ]+).*/\1/')" \
  "$commit" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$rounds" "$seconds"

for round in $(seq "$rounds"); do
  for text in "${texts[@]}"; do
    for screen in "${screens[@]}"; do
      for engine in $(printf '%s\n' "${engines[@]}" | sort -R); do
        ./bench-"$engine" --screen "$screen" --text "$text" --seconds "$seconds" | sed "s/^{/{\"round\":$round,/"
      done
    done
    echo "round $round of $rounds: $text done" >&2
  done
done

for screen in "${screens[@]}"; do
  for engine in "${engines[@]}"; do
    ./bench-"$engine" --memory --text fake --screen "$screen"
  done
done
echo "memory done" >&2
