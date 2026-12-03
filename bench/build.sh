#!/usr/bin/env bash
# Builds the harness once per layout provider: bench/build/bench-{yoga,starlight,taffy}.
#
# Yoga and Starlight compile from the sources NitroUI publishes, with the flags their CMake builds use
# and -O3. Taffy is this crate's release static library. Each provider is its own library: the harness
# calls into it through the C functions, as NitroUI's renderer does, with no inlining across.
set -euo pipefail

cd "$(dirname "$0")/.."
root=$(pwd)
out="$root/bench/build"
modules="$root/node_modules"
layout="$modules/nitro-ui-layout"
yoga="$modules/nitro-ui-layout-yoga"
starlight="$modules/nitro-ui-layout-starlight"
mkdir -p "$out"

cxx=(clang++ -std=c++20 -O3 -DNDEBUG -I"$layout/include")
cc=(clang -std=gnu11 -O3 -DNDEBUG)

# Compiles the given sources into objects under $out/$1, eight at a time.
compile() {
  local name=$1
  shift
  mkdir -p "$out/$name"
  local source object
  for source in "$@"; do
    object="$out/$name/$(echo "${source#"$modules"/}" | tr / _).o"
    if [[ $source == *.c ]]; then
      "${cc[@]}" ${FLAGS:-} -c "$source" -o "$object" &
    else
      "${cxx[@]}" ${FLAGS:-} -c "$source" -o "$object" &
    fi
    while (($(jobs -rp | wc -l) >= 8)); do wait -n; done
  done
  wait
}

compile common "$layout/Sources/NitroLayout/Handle.cpp"

# Yoga: the adapter and the pinned Yoga sources.
yoga_sources=("$yoga/Sources/Layout.cpp")
while IFS= read -r source; do yoga_sources+=("$source"); done < <(find "$yoga/yoga/yoga" -name '*.cpp' | sort)
FLAGS="-I$yoga/include -I$yoga/yoga" compile yoga "${yoga_sources[@]}"

# Starlight: the adapter and the engine sources its package.json lists.
starlight_sources=("$starlight/Sources/Node.cpp" "$starlight/Sources/Style.cpp")
while IFS= read -r source; do starlight_sources+=("$starlight/$source"); done < <(
  node -e "for (const f of require('$starlight/package.json').files) if (/^lynx\/.*\.(c|cc|cpp)$/.test(f)) console.log(f)"
)
FLAGS="-I$starlight/include -I$starlight/Generated -I$starlight/lynx -fno-omit-frame-pointer -fvisibility=hidden" \
  compile starlight "${starlight_sources[@]}"

# Taffy: this crate.
cargo build --release --quiet

# The same harness source, named for the engine it's linked with.
link() {
  local engine=$1
  shift
  "${cxx[@]}" -DENGINE="\"$engine\"" -c bench/harness.cpp -o "$out/harness-$engine.o"
  clang++ -O3 -Wl,-dead_strip -o "$out/bench-$engine" "$out/harness-$engine.o" "$out"/common/*.o "$@"
}

link yoga "$out"/yoga/*.o
link starlight "$out"/starlight/*.o
link taffy "$root/target/release/libnitro_ui_taffy_layout.a"

ls -la "$out"/bench-*
