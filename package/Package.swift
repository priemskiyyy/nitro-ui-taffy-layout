// swift-tools-version: 6.0

// NitroUI links an app's layout engine as a Swift package with a NitroLayoutProvider product: this
// one is the Rust library, built for iOS by scripts/build-ios.sh, and a C target that brings in NitroLayout,
// whose common code the provider uses. `nitro-ui prepare` copies this manifest into the app's
// .nitro/native/layout-provider, next to nitro-ui-layout.

import PackageDescription

let package = Package(
    name: "NitroLayoutTaffy",
    platforms: [.iOS(.v16)],
    products: [
        .library(name: "NitroLayoutProvider", targets: ["NitroLayoutTaffy"]),
    ],
    dependencies: [
        .package(path: "../nitro-ui-layout"),
    ],
    targets: [
        .binaryTarget(name: "NitroUITaffyLayout", path: "ios/NitroUITaffyLayout.xcframework"),
        .target(
            name: "NitroLayoutTaffy",
            dependencies: [
                .product(name: "NitroLayout", package: "nitro-ui-layout"),
                "NitroUITaffyLayout",
            ],
            path: "Sources/NitroLayoutTaffy",
            publicHeadersPath: "include"
        ),
    ]
)
