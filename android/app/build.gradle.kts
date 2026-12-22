import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

val repoRoot = rootProject.projectDir.parentFile
val coreAssets = layout.buildDirectory.dir("generated/coreAssets")

android {
    namespace = "io.github.niruvt.chakra"
    compileSdk = 35
    ndkVersion = providers.environmentVariable("ANDROID_NDK_VERSION").getOrElse("27.2.12479018")

    defaultConfig {
        applicationId = "io.github.niruvt.chakra"
        minSdk = 21
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
        externalNativeBuild {
            cmake {
                arguments += listOf("-DRUST_TARGET_DIR=${File(repoRoot, "target").absolutePath}")
            }
        }
    }

    externalNativeBuild {
        cmake {
            path = file("src/main/cpp/CMakeLists.txt")
        }
    }

    signingConfigs {
        getByName("debug") {
            storeFile = file("debug.keystore")
            storePassword = "android"
            keyAlias = "androiddebugkey"
            keyPassword = "android"
        }
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    lint {
        checkReleaseBuilds = false
    }

    androidResources {
        noCompress += listOf("gz")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets["main"].assets.srcDir(coreAssets)
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

val packsDir = File(repoRoot, "packs")

val copyCoreAssets by tasks.registering(Copy::class) {
    includeEmptyDirs = false
    from(File(repoRoot, "layouts")) { into("layouts") }
    from(packsDir) {
        include("*/*.toml")
        exclude("*/licences.toml", "emoji/**")
        eachFile { path = "layouts/$name" }
    }
    from(File(repoRoot, "i18n")) { into("i18n") }
    from(File(repoRoot, "speech")) { into("speech") }
    from(File(repoRoot, "words")) { into("words") }
    from(packsDir) {
        include("*/*")
        exclude("*/*.toml", "*/version", "emoji/**")
        eachFile { path = "words/$name" }
    }
    from(File(packsDir, "emoji")) {
        exclude("version", "licences.toml")
        into("emoji")
    }
    into(coreAssets)
}

tasks.named("preBuild") {
    dependsOn(copyCoreAssets)
}
