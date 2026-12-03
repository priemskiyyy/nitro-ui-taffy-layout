// Lays out every scenario with each engine and compares their frames with Yoga's, node by node.
//
//   node bench/compare.mjs [scenario]

import { execFileSync } from "node:child_process"
import { fileURLToPath } from "node:url"

const build = fileURLToPath(new URL("build/", import.meta.url))
const engines = ["yoga", "starlight", "taffy"]
const scenarios = process.argv[2]
  ? [process.argv[2]]
  : ["feed-10", "feed-100", "grid-1000", "deep-8", "chain-200"]

const framesOf = (engine, scenario) =>
  JSON.parse(execFileSync(`${build}bench-${engine}`, ["--frames", scenario], { encoding: "utf8" }))

// A frame differs if any edge is off by more than a hundredth of a point.
const differs = (a, b) => a.some((value, index) => Math.abs(value - b[index]) > 0.01)

for (const scenario of scenarios) {
  const [reference, ...others] = engines.map((engine) => framesOf(engine, scenario))
  for (const [index, frames] of others.entries()) {
    const engine = engines[index + 1]
    const different = frames.flatMap((frame, node) => (differs(frame, reference[node]) ? [node] : []))
    const first = different
      .slice(0, 3)
      .map((node) => `#${node} yoga ${JSON.stringify(reference[node])} ${engine} ${JSON.stringify(frames[node])}`)
    console.log(
      `${scenario.padEnd(10)} ${engine.padEnd(9)} ${different.length}/${frames.length} frames differ from Yoga`,
      first.length > 0 ? `\n  ${first.join("\n  ")}` : "",
    )
  }
}
