# nitro-ui-taffy-layout

A [NitroUI](https://nitro-ui.com) layout provider built on [Taffy](https://github.com/DioxusLabs/taffy), the Rust layout engine, with a benchmark that runs it against NitroUI's own Yoga and Lynx Starlight providers.

> [!NOTE]
> An experiment. It isn't on npm yet, and the iOS package is next. NitroUI is in alpha.

NitroUI lets an app pick its layout engine. Starlight is the default, and Yoga is the alternative. Each one is a provider that implements the C functions in nitro-ui-layout's [`Layout.h`](https://github.com/margelo/nitro-ui/tree/main/packages/nitro-ui-layout). This crate implements the same functions with Taffy, so it can stand in for either without changes to NitroUI.

## How NitroUI's layout maps onto Taffy

- **Nodes.** Each view's node is a heap object, and its address is its Taffy `NodeId`. Taffy's low-level traits walk the views' nodes directly. There is no `TaffyTree` and no second tree to keep in step, and a parent borrows its children as NitroUI's contract asks.
- **Defaults.** A node starts with React Native's style, as Yoga's and Starlight's do: a column that doesn't shrink, packs its lines at the start and is a containing block. It has no automatic minimum size, because Yoga has none.
- **The root fills the viewport**, as with Yoga and Starlight. Taffy alone would size a flex root to its content.
- **Pixel snapping follows Yoga's `roundValueToPixelGrid`.** That includes the rule for text: a measured node's start rounds down and its end rounds up, so text is never cut off.
- **Measuring.** A view is asked with Yoga's constraint modes, and never when its size is already decided. Its last eight answers are reused by Yoga's rules: the same constraint, exactly the size it answered, or a maximum its answer still fits. Min-content, which Yoga never asks for, is asked as an undefined width.
- **Absolute views** are placed in their nearest positioned ancestor, and their frames are given relative to their parent.
- **Frames** reach a view only when its frame or its insets change.

## Same layout as Yoga

`bench/compare.mjs` lays out every benchmark screen with each engine and compares each node's frame with Yoga's.

| Screen | Nodes | Taffy | Starlight |
|---|---:|---:|---:|
| Feed, 10 cards | 234 | **0** | 1 |
| Feed, 100 cards | 2,154 | **0** | 8 |
| Feed, 1,000 cards | 21,354 | **0** | 194 |
| Photo grid, 1,000 tiles | 1,001 | **0** | 0 |
| Photo grid, 10,000 tiles | 10,001 | **0** | 0 |
| Nested rows and columns, 8 levels | 511 | **0** | 226 |
| Nested rows and columns, 12 levels | 8,191 | **0** | 3,619 |
| A chain 200 views deep | 202 | **0** | 0 |
| A chain 1,000 views deep | 1,002 | **0** | 0 |

The cells count the frames that differ from Yoga's by more than a hundredth of a point. Taffy matches Yoga on every node. Starlight's differences are almost all a third of a point: its pixel rounding, which [its README](https://github.com/margelo/nitro-ui/tree/main/packages/nitro-ui-layout-starlight) notes can differ.

## Benchmarks

The benchmark is one C++ program, [`bench/harness.cpp`](bench/harness.cpp), linked once with each provider. It builds the screens above through NitroUI's C functions in the order NitroUI's renderer calls them. Every node has a frame callback, as every node belongs to a view. It times five things:

- **build:** create the nodes, set their styles and insert them;
- **first layout:** solve and apply a new screen;
- **nothing changed:** solve and apply again;
- **one view changed:** one text gets longer or shorter, or one tile changes width, somewhere different each time;
- **viewport resized:** the window switches between 390 × 844 and 430 × 932.

The results below are on a MacBook Pro with an M5 Pro. There were five interleaved rounds, and each cell is the median of the rounds' medians, with the multiple of the fastest engine's time in brackets. All tables are in [`bench/results/m5-pro-2026-12-03.md`](bench/results/m5-pro-2026-12-03.md). The machine was busy (load average around 13), so compare the engines with each other rather than the absolute times. These are numbers from a Mac. An iPhone run is next.

**Feed, 100 cards (2,154 nodes, 805 texts)**

| | Yoga | Starlight | Taffy |
|---|---:|---:|---:|
| first layout | 2.63 ms (2.96×) | 897 µs (1.01×) | **889 µs** |
| one view changed | 716 µs (8.28×) | 366 µs (4.24×) | **86 µs** |
| viewport resized | 514 µs (1.50×) | 464 µs (1.35×) | **343 µs** |
| texts measured, first layout | **806** | 1,006 | 1,006 |
| texts measured, viewport resized | 2 | 253 | **1** |

**Every screen: first layout, and one view changed**

| Screen | Yoga | Starlight | Taffy |
|---|---:|---:|---:|
| Feed, 1,000 cards | 32.2 ms · 8.89 ms | 11.5 ms · 4.65 ms | **10.7 ms · 1.43 ms** |
| Photo grid, 10,000 tiles | 65.0 ms · 65.8 ms | 2.99 ms · 2.76 ms | **2.57 ms · 1.80 ms** |
| Nested, 12 levels | 3.89 ms · 255 µs | 1.94 ms · **233 µs** | **1.72 ms** · 299 µs |
| Chain, 1,000 deep | 871 µs · 924 µs | 402 µs · 376 µs | **361 µs · 362 µs** |

What stands out:

- **When one view changes, Taffy is 3 to 4.5 times faster than Starlight on the feed, and 6 to 8 times faster than Yoga.** That's the common case in an app: a counter ticks, a message is edited, a row expands.
- **A first layout is close to Starlight.** On the feed the two are within 1 to 7% of each other. Across all the screens Taffy ranges from 2% slower to 44% faster. Yoga takes 2.3 to 4.9 times as long as Taffy, and 25 times as long on the big grid.
- **Yoga is slow on wrapping rows.** It takes 65 ms for a grid of 10,000 tiles, against 2.6 to 3 ms for the other two.
- **Taffy measures text as often as Starlight on a first layout, and about 25% more often than Yoga.** In this harness measuring costs nothing. On a phone each measurement is a TextKit call, which narrows Taffy's lead on a first layout. On a resize, Taffy measures the least, or ties with Yoga for the least.
- **Starlight is faster in one case,** a change deep inside 12 levels of nested flex, and it ties on the first layout of the 200-deep chain.

**Binary size.** The same harness, linked with dead-code stripping as an app is, then stripped:

| | Yoga | Starlight | Taffy |
|---|---:|---:|---:|
| executable | **148 KB** | 245 KB | 462 KB |
| code (`__text`) | **102 KB** | 173 KB | 299 KB |

Taffy adds about 300 KB more to an app than Yoga does, much of it Rust's standard library.

## Build, test and benchmark

Rust from [rustup](https://rustup.rs), Node and pnpm, and Xcode's command line tools.

```sh
pnpm install            # NitroUI's layout packages, which the benchmark builds from source
cargo test              # the provider through NitroUI's C functions
bench/build.sh          # bench/build/bench-{yoga,starlight,taffy}
node bench/compare.mjs  # each engine's frames against Yoga's
bench/run.sh 3 > bench/results/mine.jsonl
node bench/report.mjs bench/results/mine.jsonl
```

## License

MIT. Taffy, NitroUI and Yoga are MIT too, and Lynx is Apache-2.0.
