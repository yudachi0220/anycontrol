import java.io.FileInputStream
import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val signingProps = Properties().apply {
    val homeCfg = file("${System.getProperty("user.home")}/.config/remote-control/android-signing.properties")
    if (homeCfg.isFile) {
        FileInputStream(homeCfg).use { load(it) }
    }
}

fun signingValue(envKey: String, propKey: String): String? =
    System.getenv(envKey)?.takeIf { it.isNotBlank() }
        ?: signingProps.getProperty(propKey)?.takeIf { it.isNotBlank() }

val releaseStorePath = signingValue("RC_ANDROID_KEYSTORE_PATH", "storeFile")
val releaseStorePass = signingValue("RC_ANDROID_KEYSTORE_PASSWORD", "storePassword")
val releaseKeyAlias = signingValue("RC_ANDROID_KEY_ALIAS", "keyAlias")
val releaseKeyPass = signingValue("RC_ANDROID_KEY_PASSWORD", "keyPassword")
val hasReleaseSigning = !releaseStorePath.isNullOrBlank() &&
    !releaseStorePass.isNullOrBlank() &&
    !releaseKeyAlias.isNullOrBlank() &&
    !releaseKeyPass.isNullOrBlank() &&
    file(releaseStorePath).isFile

val appVersionName = System.getenv("RC_BUILD_VERSION")
    ?.trim()
    ?.removePrefix("v")
    ?.takeIf { it.isNotEmpty() }
    ?: "0.1.0"

// 0.1.2 -> 1002, 1.4.20 -> 1004020: grows with the semver, so Android accepts each update.
// RC_VERSION_CODE overrides the derived code: lets a versionName downgrade (e.g. aligning
// with the desktop client's number) still install over a higher code already on the device.
val appVersionCode = System.getenv("RC_VERSION_CODE")?.trim()?.toIntOrNull()?.takeIf { it > 0 }
    ?: appVersionName.substringBefore('-').split('.')
        .map { it.toIntOrNull() ?: 0 }
        .let { p -> p.getOrElse(0) { 0 } * 1_000_000 + p.getOrElse(1) { 0 } * 1_000 + p.getOrElse(2) { 0 } }
        .coerceAtLeast(1)

// Where the app looks for the shared release manifest `latest.json` (comma-separated, tried in
// order; the PC updater reads the same files). RC_UPDATE_URL overrides it for local tests.
val rcUpdateEnv = System.getenv("RC_UPDATE_URL")?.trim()
val updateManifestUrls = if (rcUpdateEnv == "off") "" else rcUpdateEnv?.takeIf { it.isNotEmpty() }
    ?: listOf(
        "https://cnb.cool/yudachi0220/anycontrol/-/releases/download/latest/latest-android.json",
        "https://github.com/yudachi0220/anycontrol/releases/latest/download/latest-android.json",
    ).joinToString(",")

android {
    namespace = "com.anycontrol"
    compileSdk = 35

    base {
        archivesName.set("anycontrol")
    }

    defaultConfig {
        applicationId = "com.anycontrol"
        minSdk = 29
        targetSdk = 35
        versionCode = appVersionCode
        versionName = appVersionName
        buildConfigField("String", "UPDATE_MANIFEST_URLS", "\"$updateManifestUrls\"")

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
        resourceConfigurations += listOf("zh", "en")
    }

    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = file(releaseStorePath!!)
                storePassword = releaseStorePass
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPass
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
        debug {
            applicationIdSuffix = ".debug"
            versionNameSuffix = "-debug"
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
            excludes += listOf("**/libiroh.so", "**/libiroh_relay.so")
        }
        dex {
            // Keep Debug uncompressed for fastest local build/install; Release overrides to true below for smallest APK.
            useLegacyPackaging = false
        }
        resources {
            excludes += listOf("/META-INF/{AL2.0,LGPL2.1}", "DebugProbesKt.bin", "META-INF/*.version")
        }
    }

    testOptions {
        unitTests {
            // Robolectric + Compose UI 自测需要 Android 资源与测试清单。
            isIncludeAndroidResources = true
        }
    }
}

androidComponents {
    onVariants(selector().withBuildType("release")) { variant ->
        variant.packaging.dex.useLegacyPackaging.set(true)
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2025.02.00")
    implementation(composeBom)

    // rememberSaveable  lives in runtime-saveable; foundation only carries it as an
    // implementation dep, so it is not on our compile classpath otherwise.
    implementation("androidx.compose.runtime:runtime-saveable:1.7.8")

    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")
    implementation("androidx.activity:activity-compose:1.10.0")

    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material:material-icons-extended")

    // Offline QR code scanner (CameraX + lightweight C++ zxing-cpp, zero GMS required)
    val cameraXVersion = "1.4.1"
    implementation("androidx.camera:camera-core:$cameraXVersion")
    implementation("androidx.camera:camera-camera2:$cameraXVersion")
    implementation("androidx.camera:camera-lifecycle:$cameraXVersion")
    implementation("androidx.camera:camera-view:$cameraXVersion")
    implementation("io.github.zxing-cpp:android:2.3.0")
    implementation("androidx.biometric:biometric:1.1.0")
    implementation("androidx.fragment:fragment-ktx:1.8.5")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.14.1")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    // Robolectric 下 createComposeRule 需要清单里声明 ComponentActivity。
    debugImplementation("androidx.compose.ui:ui-test-manifest")
}
