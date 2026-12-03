# The example app

A NitroUI app, made with `create-nitro-ui`, whose screens are written in JSX and laid out by this repository's Taffy provider, on iOS and Android. It can be built with Yoga or Starlight instead, to compare the same screens on the same phone.

- **Feed:** posts with an avatar, a name that grows and shrinks, photos and an action row. Tap a post to open its whole text: every post below it moves. Choose 20, 100 or 300 posts.
- **Chat:** bubbles at most three quarters wide that hug their lines, day markers, reactions pinned to a bubble's corner, and a composer. **Send** adds a message.
- **Shop:** 120 products in a wrapping grid, with badges, prices and ratings. Switch between two and three columns to lay every cell out again.
- **Photos:** 1,000 square tiles in a wrapping row. A new tile size lays all of them out again.
- **Benchmark:** times the layout engine on the screens above, as the app lays them out. Every view is laid out, its text is measured by the platform, and frames are given to the views.

Every view is laid out: the screens use `ScrollView`, not a virtualised `List`. The badge next to each title names the engine.

## The benchmark

**Run** shows each step on a stage below the results: the stage is emptied, the step's first state is shown, and then its change is made. Only the layout that change causes is timed: NitroUI's calls to `NLSolve` and `NLApplyLayout`, wrapped by `src/timing.ts`. It leaves out React and the rest of NitroUI, which are the same whichever engine is used.

- **Solving** is `NLSolve`: the engine, and the views measuring their text when it asks them.
- **Frames** is `NLApplyLayout`: the views being given their frames, and the platform laying its views out.

Each step runs ten times, and the screen shows the median and the fastest, and how many layout passes a change took: one, when only the change is timed. The results are also logged as one line of JSON, which `adb logcat` shows on Android. Build the app with each engine, run it on the same phone, and compare.

## Running it on a simulator

From the repository's root, with Rust from [rustup](https://rustup.rs), pnpm, [Bun](https://bun.com) for NitroUI's CLI, and Xcode:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
scripts/build-ios.sh     # the provider for iOS, as package/ios/NitroUITaffyLayout.xcframework
pnpm install             # also runs nitro-ui prepare, which links the provider into the app
cd example
pnpm ios --device <simulator UDID> --release
```

`xcrun simctl list devices available` lists the simulators' UDIDs.

## Running it on an iPhone

NitroUI's CLI runs apps on simulators. `pnpm device` builds the app in Release for a connected iPhone, signs it with your Apple developer team, then installs and opens it:

```sh
cd example
pnpm device <team ID>
```

The team ID is in Xcode, under Settings, Accounts. The phone needs Developer Mode turned on, under Settings, Privacy & Security. The first time, it also asks you to trust your developer certificate, under Settings, General, VPN & Device Management. If more than one phone is connected, add its ID: `xcrun devicectl list devices` lists them.

## Running it on Android

On a phone with USB debugging on, or an emulator. NitroUI runs on 64-bit Android: arm64-v8a, or x86_64 for the emulator. From the repository's root:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
scripts/build-android.sh  # the provider for Android, into package/android
pnpm install
cd example
pnpm android --release --device <serial>
```

`adb devices` lists the serials. The first build downloads the NDK NitroUI asks for.

## Another engine

To build the same app with another engine:

```sh
pnpm engine yoga         # or starlight, or taffy
pnpm install
pnpm ios --device <simulator UDID> --release     # or pnpm device <team ID>, or pnpm android
```
