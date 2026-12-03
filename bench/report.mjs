// Turns bench/run.sh's JSON lines into Markdown tables: for each scenario and operation, each engine's
// median time (the median of its rounds' medians) and how often it asked a view to measure text.
//
//   node bench/report.mjs bench/results/<name>.jsonl

import { readFileSync } from "node:fs"

const engines = ["yoga", "starlight", "taffy"]
const names = { yoga: "Yoga", starlight: "Starlight", taffy: "Taffy" }
const lines = readFileSync(process.argv[2], "utf8")
  .split("\n")
  .filter((line) => line.startsWith("{"))
  .map((line) => JSON.parse(line))

const median = (values) => {
  const sorted = [...values].sort((a, b) => a - b)
  const middle = Math.floor(sorted.length / 2)
  return sorted.length % 2 === 1 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2
}

const time = (microseconds) => {
  if (microseconds < 0.1) return "<0.1 µs"
  if (microseconds >= 1000) return `${(microseconds / 1000).toFixed(2)} ms`
  if (microseconds >= 10) return `${microseconds.toFixed(0)} µs`
  return `${microseconds.toFixed(1)} µs`
}

// How many times longer than the fastest engine, or "fastest".
const relative = (value, fastest) => {
  if (fastest < 0.1) return "–"
  return value === fastest ? "**fastest**" : `${(value / fastest).toFixed(2)}×`
}

const scenarios = [...new Set(lines.map((line) => line.scenario))]
const operations = [...new Set(lines.map((line) => line.operation))]
const of = (scenario, operation, engine) =>
  lines.filter((line) => line.scenario === scenario && line.operation === operation && line.engine === engine)

for (const scenario of scenarios) {
  const nodes = Math.max(...lines.filter((line) => line.scenario === scenario).map((line) => line.nodes))
  console.log(`\n### ${scenario} (${nodes.toLocaleString("en")} nodes)\n`)
  console.log(`| | ${engines.map((engine) => names[engine]).join(" | ")} | measures (${engines.map((engine) => names[engine]).join(" / ")}) |`)
  console.log(`|---|${engines.map(() => "---:").join("|")}|---:|`)
  for (const operation of operations) {
    const results = engines.map((engine) => of(scenario, operation, engine))
    if (results.some((runs) => runs.length === 0)) continue
    const medians = results.map((runs) => median(runs.map((run) => run.median_us)))
    const fastest = Math.min(...medians)
    const cells = medians.map((value) => `${time(value)} (${relative(value, fastest)})`)
    const measures = results.map((runs) => median(runs.map((run) => run.measures_per_run)))
    const counted = operation === "build" ? "" : measures.map((count) => count.toFixed(0)).join(" / ")
    console.log(`| ${operation} | ${cells.join(" | ")} | ${counted} |`)
  }
}
