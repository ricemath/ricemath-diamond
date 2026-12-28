// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathDiamond",
    products: [
        .library(name: "RiceMathDiamond", targets: ["RiceMathDiamond"]),
        .executable(name: "RiceMathDiamondExample", targets: ["RiceMathDiamondExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathDiamond", path: "Sources/CRiceMathDiamond"),
        .target(name: "RiceMathDiamond", dependencies: ["CRiceMathDiamond"]),
        .executableTarget(name: "RiceMathDiamondExample", dependencies: ["RiceMathDiamond"]),
        .testTarget(
            name: "RiceMathDiamondTests",
            dependencies: ["RiceMathDiamond", "CRiceMathDiamond"],
            path: "tests/RiceMathDiamondTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
