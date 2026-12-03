import { useState } from "react"
import { ScrollView, ScrollViewContent, Text, View } from "nitro-ui-renderer"
import { engine } from "../engine"
import { type LayoutTime, takeLayoutTime } from "../timing"
import { Header, Page, usePalette, useTap } from "../ui"
import { conversation, Messages } from "./Chat"
import { Posts } from "./Feed"
import { Tiles } from "./Photos"
import { Products } from "./Shop"

/** What the stage shows. */
type Stage =
  | { readonly screen: "empty" }
  | { readonly screen: "feed"; readonly opened: number | undefined }
  | { readonly screen: "chat"; readonly messages: number }
  | { readonly screen: "shop"; readonly width: `${number}%` }
  | { readonly screen: "photos"; readonly width: `${number}%` }
  | { readonly screen: "collapsing"; readonly header: number }
  | { readonly screen: "typing"; readonly keyboard: number }

/** A change to time: the stage is set to `from` untimed, then to `to`, and that layout is timed. */
interface Step {
  readonly name: string
  readonly from: Stage
  readonly to: Stage
}

const empty: Stage = { screen: "empty" }

const steps: readonly Step[] = [
  { name: "Feed, 100 posts: first layout", from: empty, to: { screen: "feed", opened: undefined } },
  { name: "Feed: a post opens", from: { screen: "feed", opened: undefined }, to: { screen: "feed", opened: 5 } },
  { name: "Chat, 80 messages: first layout", from: empty, to: { screen: "chat", messages: 80 } },
  { name: "Chat: a message is sent", from: { screen: "chat", messages: 80 }, to: { screen: "chat", messages: 81 } },
  { name: "Shop, 120 products: first layout", from: empty, to: { screen: "shop", width: "50%" } },
  { name: "Shop: 2 columns to 3", from: { screen: "shop", width: "50%" }, to: { screen: "shop", width: "33.333%" } },
  { name: "Photos, 1,000 tiles: first layout", from: empty, to: { screen: "photos", width: "25%" } },
  { name: "Photos: a new tile size", from: { screen: "photos", width: "25%" }, to: { screen: "photos", width: "20%" } },
  {
    name: "Photos: the header collapses",
    from: { screen: "collapsing", header: 120 },
    to: { screen: "collapsing", header: 64 },
  },
  { name: "Chat: the keyboard comes up", from: { screen: "typing", keyboard: 0 }, to: { screen: "typing", keyboard: 300 } },
]

const runs = 10

interface Result {
  readonly name: string
  /** The median time, in milliseconds, and how it splits between solving and applying. */
  readonly median: number
  readonly solving: number
  readonly applying: number
  readonly fastest: number
  /** The fewest and the most layout passes a timed change took: one each, when the timing is right. */
  readonly passes: readonly [number, number]
}

function turn(): Promise<void> {
  return new Promise<void>((resolve) => {
    setTimeout(resolve, 0)
  })
}

/** Lets React commit and NitroUI lay the window out, which both happen within a turn of the event loop. */
async function settled(): Promise<void> {
  await turn()
  await turn()
}

function passes([fewest, most]: readonly [number, number]): string {
  if (fewest === most) {
    return `${fewest} ${fewest === 1 ? "pass" : "passes"}`
  }
  return `${fewest}–${most} passes`
}

function median(values: readonly number[]): number {
  const sorted = [...values].sort((a, b) => a - b)
  const middle = Math.floor(sorted.length / 2)
  if (sorted.length % 2 === 1) {
    return sorted[middle]
  }
  return (sorted[middle - 1] + sorted[middle]) / 2
}

/**
 * Times the layout engine on the app's own screens, as the app lays them out: views measure their
 * text with UIKit and are given their frames. Each step runs ten times on the stage below the
 * results, and only the layout its change causes is timed. Build the app with each engine
 * (`pnpm engine yoga`) and run it on the same device to compare them.
 */
export function Benchmark() {
  const palette = usePalette()
  const [stage, setStage] = useState<Stage>(empty)
  const [results, setResults] = useState<readonly Result[]>([])
  const [running, setRunning] = useState(false)

  const show = async (next: Stage) => {
    setStage(next)
    await settled()
  }

  const run = async () => {
    setRunning(true)
    setResults([])
    const done: Result[] = []
    for (const step of steps) {
      const taken: LayoutTime[] = []
      for (let attempt = 0; attempt < runs; attempt += 1) {
        await show(empty)
        await show(step.from)
        takeLayoutTime()
        await show(step.to)
        taken.push(takeLayoutTime())
      }
      const totals = taken.map(({ solving, applying }) => solving + applying)
      done.push({
        name: step.name,
        median: median(totals),
        solving: median(taken.map(({ solving }) => solving)),
        applying: median(taken.map(({ applying }) => applying)),
        fastest: Math.min(...totals),
        passes: [Math.min(...taken.map(({ passes }) => passes)), Math.max(...taken.map(({ passes }) => passes))],
      })
      setResults([...done])
    }
    await show(empty)
    console.log(JSON.stringify({ engine, runs, results: done }))
    setRunning(false)
  }

  const tap = useTap(() => {
    if (!running) {
      void run()
    }
  })

  return (
    <Page>
      <Header title="Benchmark">
        <Text fontSize={15} lineHeight={20} color={palette.secondary}>
          {`How long ${engine} takes to lay out each change: solving it, with the views measuring their text, and then giving the views their frames. The median of ${runs} runs.`}
        </Text>
        <View
          gestureRecognizers={tap}
          layout={{ alignItems: "center", paddingVertical: 12 }}
          style={{ background: running ? palette.secondary : palette.accent, cornerRadius: 12 }}
        >
          <Text fontSize={17} fontWeight="semibold" color={0xffffffff}>
            {running ? "Running…" : "Run"}
          </Text>
        </View>
      </Header>
      <View layout={{ marginHorizontal: 16, marginBottom: 16 }} style={{ background: palette.card, cornerRadius: 12 }}>
        {results.map((result) => (
          <View key={result.name} layout={{ paddingHorizontal: 12, paddingVertical: 10, rowGap: 2 }}>
            <View layout={{ flexDirection: "row", alignItems: "baseline", columnGap: 8 }}>
              <Text fontSize={15} color={palette.text} layout={{ flexGrow: 1, flexShrink: 1 }}>
                {result.name}
              </Text>
              <Text fontSize={15} fontWeight="semibold" color={palette.text}>
                {`${result.median.toFixed(2)} ms`}
              </Text>
            </View>
            <Text fontSize={12} color={palette.secondary}>
              {`solving ${result.solving.toFixed(2)} · frames ${result.applying.toFixed(2)} · best ${result.fastest.toFixed(2)} · ${passes(result.passes)}`}
            </Text>
          </View>
        ))}
      </View>
      <View layout={{ height: 480, overflow: "hidden", marginHorizontal: 16, marginBottom: 24, borderWidth: 1 }} style={{ cornerRadius: 12, borderColor: palette.separator }}>
        <Shown stage={stage} />
      </View>
    </Page>
  )
}

function Shown({ stage }: { stage: Stage }) {
  if (stage.screen === "feed") {
    return <Posts count={100} opened={stage.opened} />
  }
  if (stage.screen === "chat") {
    return <Messages messages={conversation(stage.messages)} />
  }
  if (stage.screen === "shop") {
    return <Products count={120} width={stage.width} />
  }
  if (stage.screen === "photos") {
    return <Tiles count={1000} width={stage.width} />
  }
  if (stage.screen === "collapsing") {
    return (
      <View layout={{ flex: 1 }}>
        <View layout={{ height: stage.header }} />
        <ScrollView layout={{ flex: 1 }}>
          <ScrollViewContent>
            <Tiles count={1000} width="25%" />
          </ScrollViewContent>
        </ScrollView>
      </View>
    )
  }
  if (stage.screen === "typing") {
    return (
      <View layout={{ flex: 1 }}>
        <ScrollView layout={{ flex: 1 }}>
          <ScrollViewContent>
            <Messages messages={conversation(80)} />
          </ScrollViewContent>
        </ScrollView>
        <View layout={{ height: stage.keyboard }} />
      </View>
    )
  }
  if (stage.screen === "empty") {
    return null
  }
  return unreachable(stage)
}

function unreachable(value: never): never {
  throw new Error(`Unreachable: ${JSON.stringify(value)}`)
}
