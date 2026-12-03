# nitro-ui-taffy-layout

A [NitroUI](https://nitro-ui.com) layout provider built on [Taffy](https://github.com/DioxusLabs/taffy), the Rust layout engine, with a benchmark that runs it against NitroUI's own Yoga and Lynx Starlight providers.

> [!NOTE]
> For NitroUI 0.3 on iOS and Android. NitroUI is in alpha.

NitroUI lets an app pick its layout engine. Starlight is the default, and Yoga is the alternative. Each one is a provider that implements the C functions in nitro-ui-layout's [`Layout.h`](https://github.com/margelo/nitro-ui/tree/main/packages/nitro-ui-layout). This crate implements the same functions with Taffy, so it can stand in for either without changes to NitroUI.

## Using it

```sh
pnpm add nitro-ui-taffy-layout
```

Then name it in the app's `app.json` as `"layoutEngine": "nitro-ui-taffy-layout"`, run `nitro-ui prepare` (an app made with `create-nitro-ui` runs it on `pnpm install`), and rebuild the app. The package comes with the library prebuilt, so an app needs no Rust: for iOS 16 and later, on devices and on simulators on Apple silicon and Intel Macs, and for Android 8 and later, on arm64-v8a phones and x86_64 emulators.

## Results

### Every frame is Yoga's

`node bench/compare.mjs` lays out fifteen screens, with text measured by CoreText and by a fixed-width stand-in, then makes up to sixteen changes to each: 396 steps in all. After every step it compares every node's frame with the frames Taffy and Yoga give the same screen laid out afresh.

- **Taffy after a change is Taffy laid out afresh**, in all 2,065,660 frames. Skipping work never changes the result.
- **Taffy is Yoga** in all but 10 of those frames, and those 10 are within a pixel: Taffy and Yoga add up floats in different orders. Yoga itself drifts from its fresh layout after a change (it rounds in place), which is why the comparison is with a fresh layout.
- **Views measure as often as with Yoga:** 15,537 times for the screens' first layouts, against Starlight's 17,842. A measurement is a text layout, the most expensive thing a view does.

### On a Mac

The engines alone, through the same C functions NitroUI calls, on an Apple M5 Pro with text measured by CoreText. Yoga's time over each engine's, as a geometric mean across the screens, with the slowest and fastest screen in brackets:

| Operation | Starlight vs Yoga | Taffy vs Yoga |
|---|---:|---:|
| build | 0.78× (0.67×–0.92×) | **1.2×** (1.0×–1.6×) |
| first layout | **2.3×** (1.2×–38×) | 2.1× (1.1×–50×) |
| teardown | 1.3× (0.65×–24×) | **1.6×** (0.97×–26×) |
| text edited | 1.2× (0.44×–2.6×) | **3.0×** (1.3×–69×) |
| header animated | 0.12× (0.07×–0.21×) | **29×** (3.6×–625×) |
| keyboard toggled | 0.18× (0.06×–1.5×) | **37×** (1.8×–1,119×) |
| rotated | 1.0× (0.29×–32×) | **2.3×** (1.4×–37×) |
| item hidden | 1.3× (0.18×–45×) | **4.0×** (1.5×–60×) |
| item moved | 0.60× (0.13×–36×) | **4.0×** (1.8×–57×) |
| item removed | 1.3× (0.22×–22×) | **4.2×** (1.5×–50×) |
| item inserted | 0.68× (0.13×–22×) | **4.0×** (1.6×–41×) |

Taffy is faster than Yoga at everything. Starlight lays a fresh screen out about as fast, and faster on the text-heavy ones, but it's slower than Yoga at most changes. A header or the keyboard that resizes a list's scroller costs Taffy under a microsecond, whatever the list: the list keeps its layout. Yoga still walks every view in the list to snap it to pixels, and Starlight does more again.

A node takes about 960 bytes with Taffy, 940 with Starlight and 910 with Yoga. The npm package is 1.6 MB, with the library for both platforms: 960 kB for iPhones and 1.5 MB for Android phones, before an app's linker drops what it doesn't call. The [full report](bench/results/m5-pro-2026-12-03.md) has every screen and operation, and the same tables with fixed-width text.

### On phones

The [example app](example/README.md) times the same thing inside a real NitroUI app: the layout each change causes, with the platform measuring the text and the views getting their frames, on an iPhone 17 and on a Samsung Galaxy A14, a low-end Android phone. Milliseconds, the median of ten runs, the fastest in bold:

| Step | iPhone: Yoga | Starlight | Taffy | Galaxy: Yoga | Starlight | Taffy |
|---|---:|---:|---:|---:|---:|---:|
| Feed, 100 posts: first layout | 19.5 | **17.1** | 17.6 | 155.7 | **130.5** | 142.2 |
| Feed: a post opens | 1.42 | 0.82 | **0.79** | 34.7 | **10.2** | 31.2 |
| Chat, 80 messages: first layout | 7.63 | 7.12 | **7.07** | 53.5 | 56.8 | **49.9** |
| Chat: a message is sent | 0.66 | 0.50 | **0.36** | 16.3 | **6.29** | 13.8 |
| Shop, 120 products: first layout | 12.5 | 11.8 | **11.6** | 83.3 | 112.3 | **76.3** |
| Shop: 2 columns to 3 | 13.7 | 12.8 | **12.7** | 113.5 | **87.6** | 110.6 |
| Photos, 1,000 tiles: first layout | 4.27 | 2.81 | **2.44** | 43.8 | 42.1 | **36.2** |
| Photos: a new tile size | 4.33 | 3.06 | **2.55** | 30.1 | 29.0 | **22.7** |
| Photos: the header collapses | 0.18 | 0.38 | **0.03** | **2.46** | 21.3 | 12.8 |
| Chat: the keyboard comes up | 0.18 | 0.33 | **0.04** | 1.80 | 3.90 | **0.46** |

In an app, the engine is only part of the time. Text measuring and frames are the platform's work, and they're about the same whichever engine asks, so a first layout is only about 10% faster with Taffy than with Yoga. Taffy's lead shows where the engine is most of the work: a grid of photos with no text (1.7× Yoga on the iPhone), a header collapsing above a list (6×), and the keyboard coming up (4.5×).

On the Galaxy, text is slow to measure, so the number of measurements matters. When one text changes, Yoga's rules, which Taffy follows, measure it twice and Starlight measures it once, so Starlight wins those steps there. A profile of each run shows it: measuring text is about 80% of solving on that phone, and Taffy's own code takes 40% less time than Starlight's, but it asks for more measurements. Runs repeat within about 7%, so smaller differences aren't meaningful. And at 2.8125 pixels to a point, the collapsing header moves the grid by half a pixel: Taffy snaps every tile again, as a fresh layout would, where Yoga leaves them half a pixel off. The full tables, with each time split into solving and frames, are in [`bench/results`](bench/results/iphone-17-2026-12-03.md) ([Galaxy](bench/results/galaxy-a14-2026-12-03.md)).

## How NitroUI's layout maps onto Taffy

NitroUI's apps are written for Yoga, so where CSS and Yoga disagree, this provider does what Yoga does.

- **Nodes.** Each view's node is a heap object, and its address is its Taffy `NodeId`. Taffy's low-level traits walk the views' nodes directly. There is no `TaffyTree` and no second tree to keep in step, and a parent borrows its children as NitroUI's contract asks.
- **Defaults.** A node starts with React Native's style, as Yoga's and Starlight's do: a column that doesn't shrink, packs its lines at the start and is a containing block. It has no automatic minimum size, because Yoga has none.
- **The root fills the viewport**, as with Yoga and Starlight. Taffy alone would size a flex root to its content.
- **Sizing from content follows Yoga's `computeFlexBasisForChild`.** These rules are what make the frames and the number of measurements match Yoga's:
  - Content is measured within the room it has: no more than its maximum size, and no more than its container's, unless the container scrolls that way. CSS measures content with no limit and then clamps the box, so a chat bubble whose text wraps would keep its full maximum width. In Yoga, and here, it hugs the lines.
  - Percentages resolve against the room the container has, as Yoga's `ownerWidth`, even while Taffy is still sizing that container from its content.
  - A child is stretched while its container is being sized only if the container's cross size is exact. Otherwise it's measured within the room, which saves asking a text for its height at a width it won't have.
  - When a container's main size is exact and exactly one child can both grow and shrink, that child's flex basis is zero, Yoga's `singleFlexChild`. It's going to fill whatever space is left anyway, so its content isn't measured.
  - Where a container gives a child no room along an axis, because it scrolls that way or has no size there yet, the child's content is measured at its full size, as Yoga measures it. Taffy would offer the container's own space, which changes whenever the container does.
- **Caching follows Yoga's too.** Taffy keeps a node's layout for the size of the node's parent, but a node whose size is decided lays out the same in a parent of any height, unless its own height is a percentage of it. So a list in a scroller keeps its layout while the scroller grows and shrinks, as a header collapses or the keyboard comes up. Taffy would lay out every item in it again.
- **Measuring.** A view is asked with Yoga's constraint modes, and never when its size is already decided. Its last eight answers are reused by Yoga's `canUseCachedMeasurement` rules: the same constraint, exactly the size it answered, or a maximum its answer still fits. Only views that measure keep answers.
- **Pixel snapping follows Yoga's `roundValueToPixelGrid`**, including the rule for text: a measured node's start rounds down and its end rounds up, so text is never cut off. Snapping visits only what changed. A subtree Taffy left as it was is skipped when it stayed put, or when it moved with its parent by a whole number of pixels, since frames are relative to the parent.
- **Absolute views** are placed in their nearest positioned ancestor, and their frames are given relative to their parent.
- **Frames** reach a view only when its frame or its insets change.

## Safe to call back into

A view's measure callback runs inside a solve, and its frame callback inside an apply. Either can call back into the provider, as a text view reading its own insets does.

- **Reading a node is fine at any time.** Nothing in the provider holds a reference to a node while a view's callback runs. Nodes are reached through raw pointers, one field at a time.
- **A change made while a solve or an apply runs waits for it to finish**, then happens in the order it was made. Taffy is walking the tree and holds its nodes' styles, so a change can't happen mid-walk. That includes a view destroying itself or another view. A change made from a measure callback isn't lost: it leaves the tree dirty for the next solve.

The tests run under [Miri](https://github.com/rust-lang/miri), with both of Rust's aliasing models (Stacked Borrows and Tree Borrows). They cover:

- a view reading its node while it's measured;
- a view growing itself from its measure callback;
- a view destroying itself while it's given its frame.

## What's here

| Path | |
|---|---|
| `src/` | The provider, a Rust crate: the C functions (`abi.rs`), nodes (`node.rs`), styles (`style.rs`), Taffy's view of the tree (`tree.rs`), pixel snapping and frames (`frames.rs`), and changes deferred while a solve runs (`later.rs`). |
| `tests/` | The provider through the C functions NitroUI calls, held to what the Yoga provider does. |
| `package/` | The npm package: the Swift package and the CMake file NitroUI links, and the library built for iOS and Android. |
| `example/` | A NitroUI app whose screens are written in JSX, with an in-app benchmark. See its [README](example/README.md). |
| `bench/` | The benchmark: the same screens built with each engine, from C++, timed, and compared frame for frame. |
| `scripts/` | `build-ios.sh` and `build-android.sh` build the library into `package/ios/` and `package/android/`. |

## Build, test and benchmark

Rust from [rustup](https://rustup.rs), Node and pnpm, and Xcode's command line tools.

```sh
pnpm install            # NitroUI's layout packages, which the benchmark builds from source
cargo test              # the provider through NitroUI's C functions, and its parts
cargo clippy --all-targets
MIRIFLAGS=-Zmiri-permissive-provenance cargo +nightly miri test
bench/build.sh          # bench/build/bench-{yoga,starlight,taffy,null}
node bench/compare.mjs  # every frame after every step, against Yoga's
bench/run.sh 3 0.5 > bench/results/mine.jsonl     # 3 rounds, up to half a second per operation
node bench/report.mjs bench/results/mine.jsonl > bench/results/mine.md
scripts/build-ios.sh    # the library for iOS devices and simulators, as an xcframework
scripts/build-android.sh  # the library for Android's arm64-v8a and x86_64, with the NDK
```

The comment at the top of `bench/harness.cpp` lists the harness's options, such as `--screen` and `--operation`. To publish, `npm pack` in `package/` builds the library for iOS and Android first.

Miri needs `-Zmiri-permissive-provenance` because a Taffy `NodeId` is an integer: a node's address goes through one and back. `NITRO_BENCH_LOG_MEASURES=1` makes the benchmark's text views print every question they're asked, and `cargo run --release --example relayout` is a relayout loop to profile.

## License

MIT. Taffy, NitroUI and Yoga are MIT too, and Lynx is Apache-2.0.
