// Turns bench/run.sh's JSON lines into a Markdown report: where it ran, how each operation compares
// with Yoga across every screen, how often views were asked to measure, memory per node, and each
// screen's own numbers.
//
//   node bench/report.mjs bench/results/<name>.jsonl > bench/results/<name>.md

import { readFileSync } from "node:fs"

const engines = ["yoga", "starlight", "taffy"]
const challengers = ["starlight", "taffy"]
const names = { yoga: "Yoga", starlight: "Starlight", taffy: "Taffy" }
const texts = { coretext: "text measured with CoreText", fake: "fixed-width text" }

const lines = readFileSync(process.argv[2], "utf8")
  .split("\n")
  .filter((line) => line.startsWith("{"))
  .map((line) => JSON.parse(line))
const meta = lines.find((line) => line.meta !== undefined)?.meta
const timed = lines.filter((line) => line.median_us !== undefined)
const memory = lines.filter((line) => line.operation === "memory")

const unique = (values) => [...new Set(values)]
const screens = unique(timed.map((line) => line.screen))
const operations = unique(timed.map((line) => line.operation))
const nodesOf = (screen) => Math.max(...lines.filter((line) => line.screen === screen).map((line) => line.nodes))

const median = (values) => {
  const sorted = [...values].sort((a, b) => a - b)
  const middle = Math.floor(sorted.length / 2)
  if (sorted.length % 2 === 1) return sorted[middle]
  return (sorted[middle - 1] + sorted[middle]) / 2
}

const geometricMean = (values) => Math.exp(values.reduce((sum, value) => sum + Math.log(value), 0) / values.length)

// Each engine's rounds for a screen, operation and kind of text.
const rounds = new Map()
const key = (engine, text, screen, operation) => [engine, text, screen, operation].join("\t")
for (const line of timed) {
  const at = key(line.engine, line.text, line.screen, line.operation)
  rounds.set(at, [...(rounds.get(at) ?? []), line])
}

/** The median of an engine's per-round medians, or undefined if it didn't run. */
const timeOf = (engine, text, screen, operation) => {
  const found = rounds.get(key(engine, text, screen, operation))
  if (found === undefined) return undefined
  return median(found.map((line) => line.median_us))
}

const measuresOf = (engine, text, screen, operation) => {
  const found = rounds.get(key(engine, text, screen, operation))
  if (found === undefined) return undefined
  return median(found.map((line) => line.measures_per_run))
}

// Apple Silicon's clock ticks every 41.7 ns, so a time under half a microsecond is mostly the clock.
const comparable = (microseconds) => microseconds !== undefined && microseconds >= 0.5

const time = (microseconds) => {
  if (microseconds === undefined) return "–"
  if (microseconds < 0.1) return "<0.1 µs"
  if (microseconds >= 1000) return `${(microseconds / 1000).toFixed(2)} ms`
  if (microseconds >= 10) return `${microseconds.toFixed(0)} µs`
  return `${microseconds.toFixed(1)} µs`
}

/** How many times as fast as Yoga an engine is: above 1 is faster. */
const speedup = (engine, text, screen, operation) => {
  const yoga = timeOf("yoga", text, screen, operation)
  const own = timeOf(engine, text, screen, operation)
  if (!comparable(yoga) || !comparable(own)) return undefined
  return yoga / own
}

const factor = (value) => {
  if (value >= 10) return `${value.toFixed(0)}×`
  return `${value.toFixed(value >= 1 ? 1 : 2)}×`
}

const out = []
const print = (line = "") => out.push(line)

const header = () => {
  print("# NitroUI layout benchmark")
  print()
  if (meta === undefined) return
  print(`${meta.machine} (${meta.model}, ${meta.cores} cores, ${meta.memory_gb} GB), ${meta.os}, on ${meta.power}.`)
  print(`Rust ${meta.rustc}, Clang ${meta.clang}, commit ${meta.commit}, ${meta.date}.`)
  print(`${meta.rounds} rounds, each engine in a new order every round, up to ${meta.seconds} s per operation.`)
  print()
  print("Each number is the median of an engine's per-round medians. Speedups are Yoga's time over the")
  print("engine's: above 1 is faster than Yoga. Across screens they're a geometric mean, with the slowest")
  print("and fastest screen in brackets. Times under half a microsecond aren't compared.")
}

const summary = (text) => {
  print()
  print(`## Every screen, ${texts[text]}`)
  print()
  print(`| Operation | ${challengers.map((engine) => `${names[engine]} vs Yoga`).join(" | ")} |`)
  print(`|---|${challengers.map(() => "---:").join("|")}|`)
  for (const operation of operations) {
    const cells = challengers.map((engine) => {
      const speedups = screens.map((screen) => speedup(engine, text, screen, operation)).filter((value) => value !== undefined)
      if (speedups.length === 0) return "–"
      const range = `(${factor(Math.min(...speedups))}–${factor(Math.max(...speedups))})`
      return `**${factor(geometricMean(speedups))}** ${range}`
    })
    print(`| ${operation} | ${cells.join(" | ")} |`)
  }
}

const measuring = () => {
  print()
  print("## How often views are asked to measure their text")
  print()
  print("A first layout of each screen, with CoreText. Each answer a view gives costs it a text layout.")
  print()
  print(`| Screen | ${engines.map((engine) => names[engine]).join(" | ")} |`)
  print(`|---|${engines.map(() => "---:").join("|")}|`)
  const totals = engines.map(() => 0)
  for (const screen of screens) {
    const counts = engines.map((engine) => measuresOf(engine, "coretext", screen, "first layout") ?? 0)
    if (counts.every((count) => count === 0)) continue
    counts.forEach((count, index) => {
      totals[index] += count
    })
    print(`| ${screen} | ${counts.map((count) => count.toLocaleString("en")).join(" | ")} |`)
  }
  print(`| **all** | ${totals.map((total) => `**${total.toLocaleString("en")}**`).join(" | ")} |`)
}

const memoryTable = () => {
  if (memory.length === 0) return
  print()
  print("## Memory")
  print()
  print("Bytes per node with a screen built and laid out, less what the harness holds by itself.")
  print()
  print(`| Screen | Nodes | ${engines.map((engine) => names[engine]).join(" | ")} |`)
  print(`|---|---:|${engines.map(() => "---:").join("|")}|`)
  const perNode = (engine, screen) => {
    const own = memory.find((line) => line.engine === engine && line.screen === screen)
    const harness = memory.find((line) => line.engine === "null" && line.screen === screen)
    if (own === undefined || harness === undefined) return undefined
    return (own.bytes - harness.bytes) / own.nodes
  }
  const all = engines.map(() => [])
  for (const screen of unique(memory.map((line) => line.screen))) {
    const sizes = engines.map((engine) => perNode(engine, screen))
    sizes.forEach((size, index) => {
      if (size !== undefined) all[index].push(size)
    })
    const cells = sizes.map((size) => (size === undefined ? "–" : size.toFixed(0)))
    print(`| ${screen} | ${nodesOf(screen).toLocaleString("en")} | ${cells.join(" | ")} |`)
  }
  print(`| **median** | | ${all.map((sizes) => `**${median(sizes).toFixed(0)}**`).join(" | ")} |`)
}

const screenTable = (text, screen) => {
  print()
  print(`### ${screen} (${nodesOf(screen).toLocaleString("en")} nodes)`)
  print()
  print(`| Operation | ${engines.map((engine) => names[engine]).join(" | ")} | Harness alone | Measures (${engines.map((engine) => names[engine][0]).join(" / ")}) |`)
  print(`|---|${engines.map(() => "---:").join("|")}|---:|---:|`)
  for (const operation of operations) {
    const times = engines.map((engine) => timeOf(engine, text, screen, operation))
    const fastest = Math.min(...times.filter(comparable))
    const cells = times.map((value) => (comparable(value) && value === fastest ? `**${time(value)}**` : time(value)))
    const measures = engines.map((engine) => measuresOf(engine, text, screen, operation) ?? 0)
    const counted = measures.every((count) => count === 0) ? "" : measures.map((count) => count.toFixed(count % 1 === 0 ? 0 : 1)).join(" / ")
    print(`| ${operation} | ${cells.join(" | ")} | ${time(timeOf("null", text, screen, operation))} | ${counted} |`)
  }
}

const screenTables = (text) => {
  for (const screen of screens) screenTable(text, screen)
}

header()
summary("coretext")
summary("fake")
measuring()
memoryTable()
print()
print("## Each screen, text measured with CoreText")
screenTables("coretext")
print()
print("<details><summary>Each screen, fixed-width text</summary>")
screenTables("fake")
print()
print("</details>")
console.log(out.join("\n"))
