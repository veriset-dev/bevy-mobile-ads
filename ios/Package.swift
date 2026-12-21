// swift-tools-version:5.9
// Bevy Mobile Ads iOS köprüsü: Rust (bevy_mobile_ads crate) bu paketteki C işlevlerini çağırır.
// Xcode: File > Add Package Dependencies > Add Local… > bu klasör; hedefe "VerisetAds" ürününü ekleyin.
import PackageDescription

let package = Package(
    name: "VerisetAds",
    platforms: [.iOS(.v13)],
    products: [
        .library(name: "VerisetAds", targets: ["VerisetAds"]),
    ],
    dependencies: [
        // Google'ın resmi SDK'ları (sürümler: README "Sürüm tablosu")
        .package(url: "https://github.com/googleads/swift-package-manager-google-mobile-ads.git", from: "13.13.0"),
        .package(url: "https://github.com/googleads/swift-package-manager-google-user-messaging-platform.git", from: "3.1.0"),
    ],
    targets: [
        .target(
            name: "VerisetAds",
            dependencies: [
                .product(name: "GoogleMobileAds", package: "swift-package-manager-google-mobile-ads"),
                .product(name: "GoogleUserMessagingPlatform", package: "swift-package-manager-google-user-messaging-platform"),
            ],
            path: "Sources/VerisetAds",
            linkerSettings: [.linkedFramework("AppTrackingTransparency")]
        ),
    ]
)
