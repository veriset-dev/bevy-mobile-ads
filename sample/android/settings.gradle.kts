pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "bevy-mobile-ads-sample"
include(":app")
include(":bevy-mobile-ads")
project(":bevy-mobile-ads").projectDir = file("../../android")
