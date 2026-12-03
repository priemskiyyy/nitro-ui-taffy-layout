import { useState } from "react"
import { Text, View } from "nitro-ui-renderer"
import { colorOf, pick, sentence } from "../content"
import { Choice, Glyph, Header, Page, type Palette, usePalette } from "../ui"

const columns = ["2 columns", "3 columns"] as const
type Columns = (typeof columns)[number]

/** Products in a wrapping grid. Switching the number of columns lays every cell out again. */
export function Shop() {
  const palette = usePalette()
  const [layout, setLayout] = useState<Columns>("2 columns")
  const width = layout === "2 columns" ? "50%" : "33.333%"
  return (
    <Page>
      <Header title="Shop">
        <Choice options={columns} value={layout} onChange={setLayout} />
      </Header>
      <Products count={120} width={width} />
    </Page>
  )
}

/** `count` products, each `width` of the row. */
export function Products({ count, width }: { count: number; width: `${number}%` }) {
  const palette = usePalette()
  return (
    <View layout={{ flexDirection: "row", flexWrap: "wrap", paddingHorizontal: 6, paddingBottom: 24 }}>
      {Array.from({ length: count }, (_, seed) => (
        <Product key={seed} seed={seed} width={width} palette={palette} />
      ))}
    </View>
  )
}

function Product({ seed, width, palette }: { seed: number; width: `${number}%`; palette: Palette }) {
  const price = 5 + pick(seed, 300)
  const sale = seed % 4 === 0
  return (
    <View layout={{ width, padding: 6 }}>
      <View layout={{ rowGap: 8, paddingBottom: 10 }} style={{ background: palette.card, cornerRadius: 14 }}>
        <View layout={{ aspectRatio: 1 }} style={{ background: colorOf(seed), cornerRadius: 14 }}>
          {sale ? (
            <View
              layout={{ position: "absolute", top: 8, left: 8, paddingHorizontal: 6, paddingVertical: 2 }}
              style={{ background: 0xff3b30ff, cornerRadius: 6 }}
            >
              <Text fontSize={11} fontWeight="bold" color={0xffffffff}>
                SALE
              </Text>
            </View>
          ) : null}
          <View layout={{ position: "absolute", top: 8, right: 8 }}>
            <Glyph size={24} color={0xffffffcc} round />
          </View>
        </View>
        <View layout={{ paddingHorizontal: 10, rowGap: 4 }}>
          <Text fontSize={14} color={palette.text} numberOfLines={2} layout={{ maxHeight: 40 }}>
            {sentence(seed + 500, 18 + pick(seed, 40))}
          </Text>
          <View layout={{ flexDirection: "row", alignItems: "baseline", columnGap: 6, flexWrap: "wrap" }}>
            <Text fontSize={16} fontWeight="bold" color={palette.text}>
              {`$${sale ? Math.round(price * 0.7) : price}`}
            </Text>
            {sale ? (
              <Text fontSize={12} color={palette.secondary}>
                {`$${price}`}
              </Text>
            ) : null}
          </View>
          <Text fontSize={12} color={palette.secondary}>
            {`★ ${(3 + pick(seed, 20) / 10).toFixed(1)} · ${pick(seed, 900) + 12} reviews`}
          </Text>
        </View>
      </View>
    </View>
  )
}
