# screens-rust-small-phone: cancelled

- commit: 684b6bbfae92cc353d4bb679c2dd1bf79ac74d9e
- ref: rust
- run: https://github.com/plentysoftware/plenty-find/actions/runs/50373358038
- time: 2026-12-18T19:52:04Z

## Errors
```
```
## End of the log
```
> Task :shell-map:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell-map:bundleLibRuntimeToDirDebug
> Task :shell:writeDebugAarMetadata
> Task :shell:bundleLibRuntimeToDirDebug
> Task :shell-map:writeDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources
> Task :app:checkDebugAarMetadata
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-find/plenty-find/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :shell-map:extractDeepLinksDebug
> Task :app:mergeDebugResources
> Task :shell-map:processDebugManifest
> Task :shell:mapDebugSourceSetPaths

> Task :app:processDebugMainManifest
/home/runner/work/plenty-find/plenty-find/android/app/src/main/AndroidManifest.xml:32:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-find/plenty-find/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.RECORD_AUDIO was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-find/plenty-find/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.READ_EXTERNAL_STORAGE was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-find/plenty-find/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.ACTIVITY_RECOGNITION was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-find/plenty-find/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.CALL_PHONE was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-find/plenty-find/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.READ_CONTACTS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :shell-map:mapDebugSourceSetPaths
> Task :shell-map:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :shell-map:mergeDebugJniLibFolders
> Task :shell-map:mergeDebugNativeLibs NO-SOURCE
> Task :shell-map:copyDebugJniLibsProjectOnly
> Task :app:mergeLibDexDebug
> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :app:mergeDebugNativeLibs
> Task :shell:extractDebugAnnotations
> Task :app:processDebugResources

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libmaplibre.so, libplenty_find.so. Run with --info option to learn more.

> Task :app:dexBuilderDebug
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :app:mergeProjectDexDebug
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell-map:checkDebugAarMetadata
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :app:mergeExtDexDebug
> Task :shell-map:stripDebugDebugSymbols NO-SOURCE
> Task :shell-map:extractDebugAnnotations
> Task :shell-map:extractDeepLinksForAarDebug
> Task :shell-map:mergeDebugGeneratedProguardFiles
> Task :shell-map:mergeDebugConsumerProguardFiles
> Task :shell-map:prepareDebugArtProfile
> Task :shell-map:copyDebugJniLibsProjectAndLocalJars
> Task :shell-map:mergeDebugJavaResource
> Task :shell-map:prepareLintJarForPublish
> Task :shell-map:syncDebugLibJars
> Task :shell-map:bundleDebugAar
> Task :shell-map:assembleDebug
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797622833482.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-find/plenty-find/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 25s
91 actionable tasks: 91 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
made-up person seeded and screenshots allowed (files/rust: 2 files)
walk: small-phone: Settings › Plenty Connect
walk: small-phone: Settings › Plenty Connect › Join Plenty Connect
walk: small-phone: Settings › Other ways to sync
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off
walk: small-phone: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: small-phone: Settings › Your data
walk: small-phone: Settings › Your data › Choose what to export
walk: small-phone: Settings › Your data › Choose what to import
walk: small-phone: Settings › Your data › Transfer between devices
walk: small-phone: Settings › Your data › Transfer between devices › Save to a folder
walk: small-phone: Settings › Your data › Transfer between devices › Share
walk: small-phone: Settings › Your data › Transfer between devices › Send to a device nearby
walk: small-phone: Settings › Your data › Transfer between devices › From a file
```
