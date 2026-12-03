// Checks every engine's frames on every screen, with text measured both by CoreText and by the
// fixed-width measure. bench-<engine> --check changes a screen step by step and prints every frame
// after each step, then lays out a fresh copy of the screen for each step's state and prints those:
//
// - Taffy after a change must give the frames Taffy gives laying the same tree out afresh;
// - and laying a tree out afresh, it must give Yoga's frames, for every step's state.
//
// Yoga rounds frames in place, so a subtree it reuses from its cache keeps the last pass's rounding,
// and its frames after a change can be a pixel off its own fresh layout: that's counted, not checked.
//
// Both engines compute in f32, in different orders, so a position can come out one ULP apart: if that
// puts it on either side of Yoga's snapping threshold (a ten-thousandth of a pixel off the grid), the
// frames are a pixel apart. A frame that's within a pixel of Yoga's is listed, and doesn't fail the
// check. Exits with 1 if Taffy's frames after a change aren't its fresh ones, or if any is further off.
//
//   node bench/compare.mjs [screen...]

import { execFileSync } from "node:child_process"
import { fileURLToPath } from "node:url"

const build = fileURLToPath(new URL("build/", import.meta.url))
const run = (engine, ...args) => execFileSync(`${build}bench-${engine}`, args, { encoding: "utf8", maxBuffer: 1 << 30 })

const screens =
  process.argv.length > 2
    ? process.argv.slice(2)
    : run("yoga", "--list")
        .trim()
        .split("\n")
        .map((line) => line.split("\t")[0])

/** Each step's frames after the changes so far, laid out in turn (`step`) and afresh (`fresh`). */
const check = (engine, screen, text) => {
  const lines = run(engine, "--check", screen, "--text", text)
    .trim()
    .split("\n")
    .map((line) => {
      const kind = line.slice(0, line.indexOf(" "))
      const frames = line.indexOf(" [")
      return { kind, name: line.slice(kind.length + 1, frames), frames: JSON.parse(line.slice(frames + 1)) }
    })
  return { step: lines.filter((line) => line.kind === "step"), fresh: lines.filter((line) => line.kind === "fresh") }
}

// A frame differs if any edge is off by more than a hundredth of a point, or only one has a frame.
const differs = (a, b) =>
  a.some((value, index) => {
    const other = b[index]
    if (value === null || other === null) return value !== other
    return Math.abs(value - other) > 0.01
  })

/** Every frame that differs between two runs of the same steps, as "step: #node a b". */
const differences = (ours, theirs, names) =>
  ours.flatMap((step, index) =>
    step.frames.flatMap((frame, node) => {
      const other = theirs[index].frames[node]
      if (!differs(frame, other)) return []
      return [`${step.name}: #${node} ${names[0]} ${JSON.stringify(other)} ${names[1]} ${JSON.stringify(frame)}`]
    }),
  )

const framesIn = (steps) => steps.reduce((sum, step) => sum + step.frames.length, 0)

// The screens are laid out at 3 pixels a point.
const pixel = 1 / 3
// Whether a frame is within a pixel of another's on every edge.
const withinAPixel = (difference) => {
  const [ours, theirs] = difference.match(/\[[^\]]*\]/g).map((frame) => JSON.parse(frame))
  return ours.every((value, index) => value !== null && Math.abs(value - theirs[index]) <= pixel + 0.01)
}

let failed = false
const report = (label, found, total) => {
  const line = `${label} ${found.length}/${total}`
  for (const example of found.slice(0, 3)) console.log(`    ${example}`)
  return line
}

for (const text of ["coretext", "fake"]) {
  for (const screen of screens) {
    const yoga = check("yoga", screen, text)
    const starlight = check("starlight", screen, text)
    const taffy = check("taffy", screen, text)
    const total = framesIn(taffy.fresh)
    console.log(`${text.padEnd(8)} ${screen.padEnd(13)} ${taffy.step.length} steps`)
    const incremental = differences(taffy.step, taffy.fresh, ["fresh", "after changes"])
    const parity = differences(taffy.fresh, yoga.fresh, ["yoga", "taffy"])
    const farther = parity.filter((difference) => !withinAPixel(difference))
    failed = failed || incremental.length > 0 || farther.length > 0
    const lines = [
      report("  taffy after changes vs afresh", incremental, total),
      `${report("  taffy vs yoga, afresh", parity, total)} (${farther.length} more than a pixel)`,
    ]
    const drift = differences(yoga.step, yoga.fresh, ["fresh", "after changes"]).length
    const starlightParity = differences(starlight.fresh, yoga.fresh, ["yoga", "starlight"]).length
    console.log(`${lines.join("   ")}   (yoga after changes vs afresh ${drift}, starlight vs yoga ${starlightParity})`)
  }
}
process.exitCode = failed ? 1 : 0
