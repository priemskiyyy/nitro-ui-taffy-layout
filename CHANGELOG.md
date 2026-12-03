# Changelog

## 0.1.1 - 2026-12-03

The README says up front that this is an experiment, not meant for apps in production. Nothing
else changes.

## 0.1.0 - 2026-12-03

The first release: a NitroUI layout provider built on Taffy 0.16, for NitroUI 0.3 on iOS and Android.

- Implements every function in nitro-ui-layout 0.3's `Layout.h`, so an app chooses it with
  `"layoutEngine": "nitro-ui-taffy-layout"` in app.json.
- Lays out as Yoga does. On the benchmark's fifteen screens, after every change, every frame is
  within a pixel of Yoga's, and views are asked to measure their text as often as Yoga asks them.
- Faster than Yoga at everything the Mac benchmark times, and keeps a list's layout while a header or
  the keyboard resizes its scroller. In the example app, faster than Yoga at every step on an
  iPhone 17 and an iPhone 12 Pro, and at nine of ten on a Galaxy A14.
- Ships prebuilt for iOS 16 and later (arm64 devices, and arm64 and x86_64 simulators), and for
  Android 8 and later (arm64-v8a, and x86_64 for the emulator).
