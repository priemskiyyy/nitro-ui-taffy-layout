import { useState } from "react"
import { ScrollView, ScrollViewContent, Text, useSafeAreaInsets, View } from "nitro-ui-renderer"
import { colorOf, pick, sentence } from "../content"
import { Glyph, Header, type Palette, usePalette, useTap } from "../ui"

export interface Message {
  readonly seed: number
  readonly mine: boolean
}

/**
 * A conversation. A bubble is at most three quarters of the width and hugs its lines: in CSS it would
 * keep its full width once its text wraps. Sending adds a message at the end.
 */
export function Chat() {
  const palette = usePalette()
  const insets = useSafeAreaInsets()
  const [messages, setMessages] = useState(() => conversation(80))
  const send = useTap(() => setMessages([...messages, { seed: messages.length, mine: true }]))
  return (
    <View layout={{ flex: 1 }} style={{ background: palette.background }}>
      <ScrollView layout={{ flex: 1 }}>
        <ScrollViewContent>
          <Header title="Chat" />
          <Messages messages={messages} />
        </ScrollViewContent>
      </ScrollView>
      <View
        layout={{
          flexDirection: "row",
          alignItems: "flex-end",
          columnGap: 8,
          paddingHorizontal: 12,
          paddingTop: 8,
          paddingBottom: insets.bottom + 8,
        }}
        style={{ background: palette.card }}
      >
        <View
          layout={{ flexGrow: 1, flexShrink: 1, minHeight: 36, maxHeight: 120, paddingHorizontal: 12, paddingVertical: 8, borderWidth: 1 }}
          style={{ cornerRadius: 18, borderColor: palette.separator }}
        >
          <Text fontSize={16} color={palette.secondary}>
            Message
          </Text>
        </View>
        <View
          gestureRecognizers={send}
          layout={{ height: 36, paddingHorizontal: 16, justifyContent: "center" }}
          style={{ background: palette.accent, cornerRadius: 18 }}
        >
          <Text fontSize={16} fontWeight="semibold" color={0xffffffff}>
            Send
          </Text>
        </View>
      </View>
    </View>
  )
}

/** The first `count` messages of the conversation. */
export function conversation(count: number): readonly Message[] {
  return Array.from({ length: count }, (_, seed) => ({ seed, mine: seed % 3 !== 0 }))
}

export function Messages({ messages }: { messages: readonly Message[] }) {
  const palette = usePalette()
  return (
    <View layout={{ paddingHorizontal: 12, rowGap: 8, paddingBottom: 12 }}>
      {messages.map((message) => (
        <Bubble key={message.seed} message={message} palette={palette} />
      ))}
    </View>
  )
}

function Bubble({ message, palette }: { message: Message; palette: Palette }) {
  const { seed, mine } = message
  return (
    <View layout={{ rowGap: 6 }}>
      {seed % 20 === 0 ? (
        <View
          layout={{ alignSelf: "center", paddingVertical: 4, paddingHorizontal: 10 }}
          style={{ background: palette.bubble, cornerRadius: 10 }}
        >
          <Text fontSize={12} color={palette.secondary}>
            {seed === 0 ? "Yesterday" : "Today"}
          </Text>
        </View>
      ) : null}
      <View layout={{ flexDirection: "row", alignItems: "flex-end", columnGap: 8, justifyContent: mine ? "flex-end" : "flex-start" }}>
        {mine ? null : <Glyph size={28} color={colorOf(seed)} round />}
        <View
          layout={{ maxWidth: "75%", flexShrink: 1, paddingVertical: 8, paddingHorizontal: 12, rowGap: 2 }}
          style={{ background: mine ? palette.accent : palette.bubble, cornerRadius: 18 }}
        >
          <Text fontSize={16} lineHeight={21} color={mine ? 0xffffffff : palette.text}>
            {sentence(seed + 1000, 8 + pick(seed, 200))}
          </Text>
          <View layout={{ flexDirection: "row", justifyContent: "flex-end" }}>
            <Text fontSize={11} color={mine ? 0xffffffb3 : palette.secondary}>
              {`${9 + pick(seed, 12)}:${String(pick(seed + 3, 60)).padStart(2, "0")}`}
            </Text>
          </View>
          {seed % 7 === 3 ? (
            <View
              layout={{ position: "absolute", bottom: -10, right: 8, paddingHorizontal: 6, paddingVertical: 2, borderWidth: 1 }}
              style={{ background: palette.card, cornerRadius: 10, borderColor: palette.separator }}
            >
              <Text fontSize={12}>❤️ 2</Text>
            </View>
          ) : null}
        </View>
      </View>
    </View>
  )
}
