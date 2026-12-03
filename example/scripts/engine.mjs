// Chooses the layout engine the app is built with: app.json's layoutEngine, and the name the app's
// screens show. Run `pnpm install` (which runs nitro-ui prepare) and rebuild the app afterwards.
//
//   node scripts/engine.mjs <taffy|yoga|starlight>

import { readFileSync, writeFileSync } from "node:fs"
import { fileURLToPath } from "node:url"

const engines = {
  taffy: { name: "Taffy", package: "nitro-ui-taffy-layout" },
  yoga: { name: "Yoga", package: "nitro-ui-layout-yoga" },
  starlight: { name: "Starlight", package: "nitro-ui-layout-starlight" },
}

const chosen = engines[process.argv[2]]
if (chosen === undefined) {
  console.error(`Usage: node scripts/engine.mjs <${Object.keys(engines).join("|")}>`)
  process.exit(1)
}

const app = fileURLToPath(new URL("../app.json", import.meta.url))
const config = JSON.parse(readFileSync(app, "utf8"))
writeFileSync(app, `${JSON.stringify({ ...config, layoutEngine: chosen.package }, undefined, 2)}\n`)

const engine = fileURLToPath(new URL("../src/engine.ts", import.meta.url))
writeFileSync(
  engine,
  `// Written by \`node scripts/engine.mjs <taffy|yoga|starlight>\`, with app.json's layoutEngine.\nexport const engine = ${JSON.stringify(chosen.name)}\n`,
)
console.log(`The app is laid out by ${chosen.name} (${chosen.package}). Run pnpm install, then rebuild it.`)
