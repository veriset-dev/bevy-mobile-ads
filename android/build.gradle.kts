// Bevy Mobile Ads — Android köprü modülü. Oyunun Gradle derlemesine `include(":bevy-mobile-ads")` ile eklenir.
// Java ile yazıldı: oyun projesinde Kotlin eklentisi gerekmez, her AGP sürümüyle çalışır.
plugins { id("com.android.library") }

android {
    namespace = "org.veriset.ads"
    compileSdk = 36
    defaultConfig {
        minSdk = 24
        consumerProguardFiles("consumer-rules.pro")
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    // Google'ın resmi SDK'ları (sürümler: README "Sürüm tablosu")
    api("com.google.android.gms:play-services-ads:25.6.0")
    api("com.google.android.ump:user-messaging-platform:4.0.0")
}

