import type {} from "nitro-ui-layout"

// NitroUI's renderer lays a window out after each React commit by calling the layout engine's
// NLSolve and NLApplyLayout, which it finds on globalThis.nitroLayout each time. Wrapping them adds
// up how long each takes. Solving is the engine with the views measuring their text, and applying is
// the views being given their frames. Everything else React and NitroUI do is left out.

let solving = 0
let applying = 0
let passes = 0
let installed = false

export function installTiming(): void {
  if (installed) {
    return
  }
  installed = true
  const layout = globalThis.nitroLayout
  const solve = layout.NLSolve
  const apply = layout.NLApplyLayout
  layout.NLSolve = (root, width, height) => {
    const started = performance.now()
    solve(root, width, height)
    solving += performance.now() - started
    passes += 1
  }
  layout.NLApplyLayout = (root) => {
    const started = performance.now()
    apply(root)
    applying += performance.now() - started
  }
}

/** The time spent laying out since the last call, in milliseconds, and in how many passes. */
export interface LayoutTime {
  /** Solving: the engine, and the views measuring their text. */
  readonly solving: number
  /** Applying: the views being given their frames. */
  readonly applying: number
  readonly passes: number
}

export function takeLayoutTime(): LayoutTime {
  const taken = { solving, applying, passes }
  solving = 0
  applying = 0
  passes = 0
  return taken
}
