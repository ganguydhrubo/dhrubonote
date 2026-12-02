// swift-tools-version: 5.9

import PackageDescription

// DhruboNote Camera: a Camera Extension that shows the person's camera with an DhruboNote badge while
// DhruboNote records. `scripts/bundle.mjs` assembles the two executables into `DhruboNote Camera.app`,
// which holds the system extension and feeds it. See README.md and PROVENANCE.md.
let package = Package(
  name: "DhruboNoteCamera",
  platforms: [.macOS("14.0")],
  products: [
    .executable(name: "dhrubonote-camera", targets: ["WatermarkHelper"]),
    .executable(name: "dhrubonote-camera-extension", targets: ["WatermarkExtension"]),
  ],
  targets: [
    .target(name: "WatermarkKit"),
    .executableTarget(name: "WatermarkHelper", dependencies: ["WatermarkKit"]),
    .executableTarget(name: "WatermarkExtension", dependencies: ["WatermarkKit"]),
    .testTarget(name: "WatermarkKitTests", dependencies: ["WatermarkKit"]),
  ]
)
