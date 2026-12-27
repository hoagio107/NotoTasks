import org.jetbrains.kotlin.gradle.tasks.KotlinCompile

plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.android.library) apply false
    alias(libs.plugins.kotlin.android) apply false
    alias(libs.plugins.kotlin.compose) apply false
}

subprojects {
    // Enforce zero Kotlin compiler warnings across all hand-written modules.
    // (:core-rust compiles UniFFI-generated bindings that may contain generated lint suppressions.)
    if (name != "core-rust") {
        tasks.withType<KotlinCompile>().configureEach {
            compilerOptions {
                allWarningsAsErrors.set(true)
            }
        }
    }
}
