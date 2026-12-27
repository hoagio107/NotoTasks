pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "NotoTasksAndroid"

include(
    ":core-rust",
    ":core-ui",
    ":core-auth",
    ":feature-alarm",
    ":feature-widget",
    ":feature-tasks",
    ":app-nototasks",
)
