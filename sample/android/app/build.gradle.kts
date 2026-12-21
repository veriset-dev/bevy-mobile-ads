plugins { id("com.android.application") }

android {
    namespace = "org.veriset.ads.sample"
    compileSdk = 36
    defaultConfig {
        applicationId = "org.veriset.ads.sample"
        minSdk = 24
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += listOf("arm64-v8a") }
        manifestPlaceholders["gadAppId"] = (project.findProperty("gadAppId") as String?) ?: "ca-app-pub-3940256099942544~3347511713"
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    // R8 denemesi: küçültülmüş yayın derlemesi, kolay kurulsun diye hata ayıklama anahtarıyla imzalı
    buildTypes {
        release {
            isMinifyEnabled = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            signingConfig = signingConfigs.getByName("debug")
        }
    }
    // Rust kütüphanesi: build.sh cargo çıktısını buraya kopyalar
    sourceSets["main"].jniLibs.directories.add("src/main/jniLibs")
}

dependencies {
    implementation(project(":bevy-mobile-ads"))
    // android-activity 0.6 ile uyumlu GameActivity (prefab AÇILMAZ, C katmanı Rust tarafında)
    implementation("androidx.games:games-activity:4.4.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
}
