# nitro-ui-taffy-layout

A [NitroUI](https://nitro-ui.com) layout engine built on [Taffy](https://github.com/DioxusLabs/taffy), the Rust layout library. It lays an app out as NitroUI's Yoga provider does, frame for frame, and faster.

> **An experiment**, not meant for apps in production. NitroUI itself is in alpha.

On a Mac, timing the engines alone, it's faster than Yoga at everything the benchmark does. It's twice as fast at a first layout and three to four times as fast at most changes. When a header or the keyboard resizes a list's scroller, it's about thirty times as fast on average, because the list keeps its layout. Across 396 changes to fifteen screens, every frame is within a pixel of Yoga's, and views are asked to measure their text as often as with Yoga, or less often.

Inside an app on an iPhone, where the platform's text measuring and frames take most of the time, a change is laid out 1.1 to 2 times as fast as with Yoga, and five to seven times as fast when a header or the keyboard resizes a list. The benchmarks, on a Mac and on three phones, are in [the repository](https://github.com/priemskiyyy/nitro-ui-taffy-layout#results).

## Using it

```sh
pnpm add nitro-ui-taffy-layout
```

Name it as the app's layout engine in `app.json`:

```json
{
  "layoutEngine": "nitro-ui-taffy-layout"
}
```

Then run `nitro-ui prepare`, which `pnpm install` runs in an app made with `create-nitro-ui`, and rebuild the app. Nothing else changes: the app's screens, styles and views stay as they are.

## What it supports

- NitroUI 0.3, with nitro-ui-layout 0.3.0.
- iOS 16 and later: devices, and simulators on Apple silicon and Intel Macs.
- Android 8 and later, on the ABIs NitroUI builds: arm64-v8a for phones, and x86_64 for the emulator.

The library comes prebuilt for both, so an app needs no Rust toolchain.

## How it lays out

NitroUI's apps are written for Yoga, so where CSS and Yoga disagree, this does what Yoga does: content is measured within the room it has, percentages resolve against that room, frames snap to pixels by Yoga's rules, and text views are asked to measure as often as Yoga asks them. Views are given their frames only when they change.

## License

MIT. The library links Taffy, which is MIT too: see `THIRD-PARTY-NOTICES.md`.
