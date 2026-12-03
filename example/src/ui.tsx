import { type PropsWithChildren, useLayoutEffect, useMemo, useRef } from "react"
import { Platform } from "nitro-ui-core"
import {
  ScrollView,
  ScrollViewContent,
  TapGestureRecognizer,
  Text,
  useColorScheme,
  useSafeAreaInsets,
  View,
  type ViewProps,
} from "nitro-ui-renderer"
import { engine } from "./engine"

type GestureRecognizers = NonNullable<ViewProps["gestureRecognizers"]>

export interface Palette {
  readonly background: number
  readonly card: number
  readonly text: number
  readonly secondary: number
  readonly separator: number
  readonly accent: number
  readonly bubble: number
}

const light: Palette = {
  background: 0xf2f2f7ff,
  card: 0xffffffff,
  text: 0x000000ff,
  secondary: 0x8a8a8eff,
  separator: 0xd1d1d6ff,
  accent: 0x0a84ffff,
  bubble: 0xe9e9ebff,
}

const dark: Palette = {
  background: 0x000000ff,
  card: 0x1c1c1eff,
  text: 0xffffffff,
  secondary: 0x98989fff,
  separator: 0x38383aff,
  accent: 0x0a84ffff,
  bubble: 0x2c2c2eff,
}

export function usePalette(): Palette {
  return useColorScheme() === "dark" ? dark : light
}

/** A tap on a view, calling the latest `onTap`. */
export function useTap(onTap: () => void): GestureRecognizers {
  const latest = useRef(onTap)
  useLayoutEffect(() => {
    latest.current = onTap
  })
  return useMemo(() => {
    const tap = new TapGestureRecognizer()
    tap.onTap = () => latest.current()
    return [tap]
  }, [])
}

/** A screen that scrolls, on the screen's background. NitroUI's scroll view takes one content view. */
export function Page({ children }: PropsWithChildren) {
  const palette = usePalette()
  return (
    <ScrollView layout={{ flex: 1 }} style={{ background: palette.background }}>
      <ScrollViewContent>{children}</ScrollViewContent>
    </ScrollView>
  )
}

/** A screen's title, and which engine laid it out. */
export function Header({ title, children }: PropsWithChildren<{ title: string }>) {
  const palette = usePalette()
  // An iOS scroll view keeps its content below the status bar, and an Android one doesn't.
  const { top } = useSafeAreaInsets()
  const below = Platform.select({ ios: 0, android: top })
  return (
    <View layout={{ paddingHorizontal: 16, paddingTop: below + 8, paddingBottom: 12, rowGap: 10 }}>
      <View layout={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
        <Text fontSize={34} fontWeight="bold" color={palette.text}>
          {title}
        </Text>
        <View
          layout={{ paddingHorizontal: 10, paddingVertical: 4 }}
          style={{ background: palette.accent, cornerRadius: 12 }}
        >
          <Text fontSize={13} fontWeight="semibold" color={0xffffffff}>
            {engine}
          </Text>
        </View>
      </View>
      {children}
    </View>
  )
}

/** A row of choices, one of them chosen. */
export function Choice<Value extends string>({
  options,
  value,
  onChange,
}: {
  options: readonly Value[]
  value: Value
  onChange: (value: Value) => void
}) {
  const palette = usePalette()
  return (
    <View layout={{ flexDirection: "row", padding: 2 }} style={{ background: palette.bubble, cornerRadius: 9 }}>
      {options.map((option) => (
        <Option key={option} label={option} chosen={option === value} onTap={() => onChange(option)} />
      ))}
    </View>
  )
}

function Option({ label, chosen, onTap }: { label: string; chosen: boolean; onTap: () => void }) {
  const palette = usePalette()
  const tap = useTap(onTap)
  return (
    <View
      gestureRecognizers={tap}
      layout={{ flex: 1, alignItems: "center", paddingVertical: 6 }}
      style={{ background: chosen ? palette.card : undefined, cornerRadius: 7 }}
    >
      <Text fontSize={13} fontWeight={chosen ? "semibold" : "regular"} color={palette.text}>
        {label}
      </Text>
    </View>
  )
}

/** A square standing in for an icon. */
export function Glyph({ size, color, round }: { size: number; color: number; round?: boolean }) {
  return (
    <View
      layout={{ width: size, height: size }}
      style={{ background: color, cornerRadius: round === true ? size / 2 : size / 4 }}
    />
  )
}
