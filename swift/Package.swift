// swift-tools-version: 6.0
import PackageDescription

// The C library `ricemath_nufft_capi` must be built first (cargo build --release -p ricemath-nufft-capi).
// The manifest has no unsafeFlags. Pass the folder of the library on the command line:
// -Xlinker -L<folder> -Xlinker -rpath -Xlinker <folder>.
let package = Package(
    name: "RiceMathNufft",
    products: [
        .library(name: "RiceMathNufft", targets: ["RiceMathNufft"]),
        .executable(name: "RiceMathNufftExample", targets: ["RiceMathNufftExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathNufft", path: "Sources/CRiceMathNufft"),
        .target(name: "RiceMathNufft", dependencies: ["CRiceMathNufft"]),
        .executableTarget(name: "RiceMathNufftExample", dependencies: ["RiceMathNufft"]),
        .testTarget(
            name: "RiceMathNufftTests",
            dependencies: ["RiceMathNufft"],
            path: "tests/RiceMathNufftTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
