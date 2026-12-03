import { useState } from "react"
import { Text, View } from "nitro-ui-renderer"
import { colorOf, handleOf, nameOf, pick, sentence } from "../content"
import { Choice, Glyph, Header, Page, type Palette, usePalette, useTap } from "../ui"

const sizes = ["20", "100", "300"] as const
type Size = (typeof sizes)[number]

/** A social feed. Tapping a post opens its whole text, which moves every post below it. */
export function Feed() {
  const palette = usePalette()
  const [size, setSize] = useState<Size>("100")
  return (
    <Page>
      <Header title="Feed">
        <Choice options={sizes} value={size} onChange={setSize} />
      </Header>
      <Posts count={Number(size)} />
    </Page>
  )
}

/** `count` posts, and the post at `opened`, if any, showing its whole text. */
export function Posts({ count, opened }: { count: number; opened?: number }) {
  const palette = usePalette()
  return (
    <View layout={{ paddingHorizontal: 12, rowGap: 12, paddingBottom: 24 }}>
      {Array.from({ length: count }, (_, index) => (
        <Post key={index} seed={index} opened={index === opened} palette={palette} />
      ))}
    </View>
  )
}

function Post({ seed, opened, palette }: { seed: number; opened: boolean; palette: Palette }) {
  const [tapped, setTapped] = useState(false)
  const open = opened || tapped
  const tap = useTap(() => setTapped(!tapped))
  return (
    <View
      gestureRecognizers={tap}
      layout={{ padding: 12, rowGap: 10, borderWidth: 1 }}
      style={{ background: palette.card, cornerRadius: 16, borderColor: palette.separator }}
    >
      <View layout={{ flexDirection: "row", alignItems: "center", columnGap: 10 }}>
        <Glyph size={40} color={colorOf(seed)} round />
        <View layout={{ flexGrow: 1, flexShrink: 1, rowGap: 2 }}>
          <Text fontSize={16} fontWeight="semibold" color={palette.text} numberOfLines={1}>
            {nameOf(seed)}
          </Text>
          <Text fontSize={14} color={palette.secondary} numberOfLines={1}>
            {handleOf(seed)}
          </Text>
        </View>
        <Text fontSize={14} color={palette.secondary}>
          {`${pick(seed, 59) + 1}m`}
        </Text>
      </View>
      <Text fontSize={16} lineHeight={22} color={palette.text} numberOfLines={open ? 0 : 3}>
        {sentence(seed, 60 + pick(seed, 280))}
      </Text>
      {seed % 3 === 0 ? (
        <View layout={{ width: "100%", aspectRatio: 16 / 9 }} style={{ background: colorOf(seed + 7), cornerRadius: 12 }} />
      ) : null}
      <View layout={{ flexDirection: "row", justifyContent: "space-between" }}>
        {["Reply", "Repost", "Like", "Share"].map((action, index) => (
          <View key={action} layout={{ flexDirection: "row", alignItems: "center", columnGap: 4 }}>
            <Glyph size={16} color={palette.secondary} />
            <Text fontSize={13} color={palette.secondary}>
              {String(pick(seed * 4 + index, 900))}
            </Text>
          </View>
        ))}
      </View>
    </View>
  )
}
