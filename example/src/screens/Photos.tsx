import { useState } from "react"
import { View } from "nitro-ui-renderer"
import { colorOf } from "../content"
import { Choice, Header, Page } from "../ui"

const sizes = ["Small", "Medium", "Large"] as const
type Size = (typeof sizes)[number]

const widths: Record<Size, `${number}%`> = { Small: "20%", Medium: "25%", Large: "33.333%" }

/** A thousand square tiles wrapping in a row. A new tile size lays every one of them out again. */
export function Photos() {
  const [size, setSize] = useState<Size>("Medium")
  return (
    <Page>
      <Header title="Photos">
        <Choice options={sizes} value={size} onChange={setSize} />
      </Header>
      <Tiles count={1000} width={widths[size]} />
    </Page>
  )
}

/** `count` square tiles, each `width` of the row. */
export function Tiles({ count, width }: { count: number; width: `${number}%` }) {
  return (
    <View layout={{ flexDirection: "row", flexWrap: "wrap" }}>
      {Array.from({ length: count }, (_, seed) => (
        <View key={seed} layout={{ width, aspectRatio: 1, padding: 1 }}>
          <View layout={{ flex: 1 }} style={{ background: colorOf(seed) }} />
        </View>
      ))}
    </View>
  )
}
