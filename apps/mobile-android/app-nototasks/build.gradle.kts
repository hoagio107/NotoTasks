import java.io.File

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

fun readDotEnvValue(files: List<File>, keys: List<String>): String {
    for (key in keys) {
        val envVal = System.getenv(key)?.trim()
        if (!envVal.isNullOrEmpty()) return envVal
    }
    for (file in files) {
        if (!file.isFile) continue
        for (rawLine in file.readLines()) {
            val line = rawLine.trim()
            if (line.isEmpty() || line.startsWith("#")) continue
            val idx = line.indexOf('=')
            if (idx <= 0) continue
            val k = line.substring(0, idx).trim().removePrefix("export ").trim()
            if (k in keys) {
                val v = line.substring(idx + 1).trim().trim('"', '\'')
                if (v.isNotEmpty()) return v
            }
        }
    }
    return ""
}

val envCandidates = listOf(
    rootProject.file(".env.local"),
    rootProject.file("../../.env.local"),
)
val pcloudClientId = readDotEnvValue(
    envCandidates,
    listOf("EXPO_PUBLIC_PCLOUD_CLIENT_ID", "NOTOPLUS_PCLOUD_CLIENT_ID"),
)
val googleTasksClientId = readDotEnvValue(
    envCandidates,
    listOf(
        "EXPO_PUBLIC_GOOGLE_ANDROID_CLIENT_ID",
        "NOTOPLUS_GOOGLE_ANDROID_CLIENT_ID",
        "NOTOPLUS_GOOGLE_CLIENT_ID",
    ),
)
val releaseStoreFile = readDotEnvValue(envCandidates, listOf("NOTOPLUS_KEYSTORE_FILE"))
val releaseStorePassword = readDotEnvValue(envCandidates, listOf("NOTOPLUS_KEYSTORE_PASSWORD"))
val releaseKeyAlias = readDotEnvValue(envCandidates, listOf("NOTOPLUS_KEY_ALIAS"))
val releaseKeyPassword = readDotEnvValue(envCandidates, listOf("NOTOPLUS_KEY_PASSWORD"))
val hasReleaseKeystore = releaseStoreFile.isNotEmpty() && File(releaseStoreFile).isFile
val includeEmulatorAbi = (project.findProperty("includeEmulatorAbi")?.toString() == "true")
val isBundleTask = gradle.startParameter.taskNames.any { it.contains("bundle", ignoreCase = true) }

android {
    namespace = "com.hoagio107.nototasks"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.hoagio107.nototasks"
        minSdk = 26
        targetSdk = 36
        versionCode = 13
        versionName = "2.2.0"

        buildConfigField("String", "PCLOUD_CLIENT_ID", "\"${pcloudClientId.replace("\"", "")}\"")
        buildConfigField("String", "GOOGLE_TASKS_CLIENT_ID", "\"${googleTasksClientId.replace("\"", "")}\"")
        buildConfigField("String", "PCLOUD_REDIRECT_URI", "\"nototasks://pcloud-callback\"")
        buildConfigField("String", "GOOGLE_REDIRECT_URI", "\"nototasks://google-callback\"")
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    flavorDimensions += "distribution"
    productFlavors {
        create("github") {
            dimension = "distribution"
            buildConfigField("boolean", "ENABLE_GITHUB_UPDATER", "true")
            buildConfigField("String", "GITHUB_UPDATE_REPO", "\"hoagio107/NotoTasks\"")
            buildConfigField("String", "DISTRIBUTION_CHANNEL", "\"github\"")
        }
        create("play") {
            dimension = "distribution"
            buildConfigField("boolean", "ENABLE_GITHUB_UPDATER", "false")
            buildConfigField("String", "GITHUB_UPDATE_REPO", "\"\"")
            buildConfigField("String", "DISTRIBUTION_CHANNEL", "\"play\"")
        }
    }

    signingConfigs {
        if (hasReleaseKeystore) {
            create("release") {
                storeFile = File(releaseStoreFile)
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    splits {
        abi {
            isEnable = !isBundleTask
            reset()
            if (includeEmulatorAbi) {
                include("arm64-v8a", "x86_64")
            } else {
                include("arm64-v8a")
            }
            isUniversalApk = false
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            signingConfig = if (hasReleaseKeystore) {
                signingConfigs.getByName("release")
            } else {
                signingConfigs.getByName("debug")
            }
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
        debug {
            isMinifyEnabled = false
        }
    }

    lint {
        abortOnError = true
        checkDependencies = true
        lintConfig = rootProject.file("lint.xml")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    implementation(project(":core-rust"))
    implementation(project(":core-ui"))
    implementation(project(":core-auth"))
    implementation(project(":feature-alarm"))
    implementation(project(":feature-widget"))
    implementation(project(":feature-tasks"))
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.appcompat)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    testImplementation(libs.junit)
}
