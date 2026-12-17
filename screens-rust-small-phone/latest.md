# screens-rust-small-phone: success

- commit: 8325eb0c0c60b2352a3d2247dbb556d6edc8e002
- ref: rust
- run: https://github.com/plentysoftware/plenty-find/actions/runs/49990136835
- time: 2026-12-17T06:34:41Z

## Errors
```
```
## End of the log
```
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :shell-map:bundleLibCompileToJarDebug
> Task :shell:mergeDebugAssets
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :shell-map:generateDebugAssets UP-TO-DATE
> Task :shell-map:mergeDebugAssets
> Task :app:mergeDebugAssets
> Task :app:compressDebugAssets
> Task :app:generateDebugGlobalSynthetics
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell-map:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell-map:bundleLibRuntimeToDirDebug
> Task :shell:writeDebugAarMetadata
> Task :shell:bundleLibRuntimeToDirDebug
> Task :shell-map:writeDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:checkDebugAarMetadata
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug
> Task :app:mergeDebugResources
> Task :shell-map:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-find/plenty-find/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:95:9-96:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:95 to replace other declarations but no other declaration present

> Task :shell:mapDebugSourceSetPaths
> Task :shell-map:processDebugManifest
> Task :shell:compileDebugLibraryResources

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

> Task :app:mergeLibDexDebug
> Task :app:processDebugManifest
> Task :shell-map:mapDebugSourceSetPaths
> Task :shell-map:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :shell-map:mergeDebugJniLibFolders
> Task :shell-map:mergeDebugNativeLibs NO-SOURCE
> Task :shell-map:copyDebugJniLibsProjectOnly
> Task :app:processDebugManifestForPackage
> Task :app:mergeDebugNativeLibs
> Task :app:processDebugResources
> Task :app:mergeExtDexDebug
> Task :app:validateSigningDebug
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libmaplibre.so, libplenty_find.so. Run with --info option to learn more.

> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell-map:checkDebugAarMetadata
> Task :shell-map:stripDebugDebugSymbols NO-SOURCE
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :shell-map:copyDebugJniLibsProjectAndLocalJars
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
> Task :shell-map:extractDebugAnnotations
> Task :shell-map:extractDeepLinksForAarDebug
> Task :shell-map:mergeDebugGeneratedProguardFiles
> Task :shell-map:mergeDebugConsumerProguardFiles
> Task :shell-map:prepareDebugArtProfile
> Task :shell-map:prepareLintJarForPublish
> Task :shell-map:mergeDebugJavaResource
> Task :shell-map:syncDebugLibJars
> Task :shell-map:bundleDebugAar
> Task :shell-map:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797488172580.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-find/plenty-find/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 34s
91 actionable tasks: 91 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
made-up person seeded and screenshots allowed (files/rust: 2 files)
54 screenshots, 0 problems: out/report.md
```
