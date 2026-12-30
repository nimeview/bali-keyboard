plugins {
    id("com.android.application")
}

// Создаётся скриптом build-android.sh: мост Kotlin, библиотеки ядра, словари, раскладки, шрифт.
val shared = layout.projectDirectory.dir("src/shared")

android {
    namespace = "dev.balikeyboard"
    compileSdk = 36
    buildToolsVersion = "36.1.0"
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "dev.balikeyboard"
        minSdk = 28
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    sourceSets.named("main") {
        kotlin.directories += shared.dir("kotlin").asFile.path
        assets.directories += shared.dir("assets").asFile.path
        jniLibs.directories += shared.dir("jniLibs").asFile.path
    }
    testOptions.unitTests.isReturnDefaultValues = true
}

dependencies {
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    // Нужна только созданному UniFFI коду для @RequiresApi.
    compileOnly("androidx.annotation:annotation:1.9.1")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250517")
}
