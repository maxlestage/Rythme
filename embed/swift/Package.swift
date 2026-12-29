// swift-tools-version:5.9
import PackageDescription

// The library itself: `embed/build.sh ios` makes `RythmeCore.xcframework` for the iPhone, the
// simulator and the Mac. Elsewhere (the tests on Linux), `CRythme` names `librythme_embed`.
#if os(macOS)
let core: Target = .binaryTarget(name: "CRythme", path: "RythmeCore.xcframework")
#else
let core: Target = .systemLibrary(name: "CRythme")
#endif

let package = Package(
    name: "Rythme",
    platforms: [.iOS(.v13), .macOS(.v10_15)],
    products: [.library(name: "Rythme", targets: ["Rythme"])],
    targets: [
        core,
        .target(name: "Rythme", dependencies: ["CRythme"]),
        .testTarget(name: "RythmeTests", dependencies: ["Rythme"]),
    ]
)
