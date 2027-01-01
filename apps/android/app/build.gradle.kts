import com.android.build.api.variant.ApplicationAndroidComponentsExtension

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

/** Android's name for each kind of processor, with Rust's name and the prefix of the NDK's compiler. */
val processors = mapOf(
    "arm64-v8a" to ("aarch64-linux-android" to "aarch64-linux-android"),
    "armeabi-v7a" to ("armv7-linux-androideabi" to "armv7a-linux-androideabi"),
    "x86_64" to ("x86_64-linux-android" to "x86_64-linux-android"),
)
// Phones. For an emulator on a PC: -Pabis=x86_64
val abis = (findProperty("abis") as String? ?: "arm64-v8a,armeabi-v7a").split(",")
val oldestAndroid = 26
/** The same as the desktop app's, because they are released together. */
val newest = findProperty("newest") as String? ?: "0.3.0"
val keystore: String? = System.getenv("YAPADOO_KEYSTORE")
/** Where installed apps look for a new version. Only a signed build can be updated. */
val updates = findProperty("updates") as String?
    ?: if (keystore != null) "https://github.com/cleonuke/yapadoo/releases/latest/download/android.json" else ""

android {
    namespace = "app.yapadoo"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "app.yapadoo"
        minSdk = oldestAndroid
        targetSdk = 37
        versionCode = newest.split(".").fold(0) { code, part -> code * 1000 + part.toInt() }
        versionName = newest
        buildConfigField("String", "UPDATES", "\"$updates\"")
        // Only for trying updates with a server on your own computer.
        manifestPlaceholders["cleartext"] = updates.startsWith("http:")
        ndk.abiFilters += abis
    }
    signingConfigs {
        // Kept out of the repo. Without them, a release build is signed with this computer's debug key.
        if (keystore != null) {
            create("release") {
                storeFile = file(keystore)
                storePassword = System.getenv("YAPADOO_KEYSTORE_PASSWORD")
                keyAlias = "yapadoo"
                keyPassword = System.getenv("YAPADOO_KEYSTORE_PASSWORD")
            }
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }
    buildFeatures.compose = true
    buildFeatures.buildConfig = true
    // Compressed in the APK, which makes the download a good deal smaller.
    packaging.jniLibs.useLegacyPackaging = true
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.activity:activity-compose:1.13.1")
    testImplementation("junit:junit:4.13.2")
}

/** Builds the Rust core for each processor. */
abstract class BuildCore : DefaultTask() {
    @get:Input abstract val targets: MapProperty<String, String>
    @get:Input abstract val linkers: MapProperty<String, String>
    @get:Internal abstract val repo: DirectoryProperty
    @get:OutputDirectory abstract val libraries: DirectoryProperty
    @get:Inject abstract val exec: ExecOperations

    @TaskAction
    fun build() {
        targets.get().forEach { (abi, target) ->
            val variable = target.uppercase().replace('-', '_')
            exec.exec {
                workingDir = repo.get().asFile
                environment("CARGO_TARGET_${variable}_LINKER", linkers.get().getValue(abi))
                // Phones with 16 KB memory pages refuse libraries aligned to less.
                // The speech engine needs Neon, which Rust doesn't assume on 32-bit phones. All of them have it.
                val neon = if (abi == "armeabi-v7a") " -Ctarget-feature=+neon" else ""
                environment("CARGO_TARGET_${variable}_RUSTFLAGS", "-Clink-arg=-Wl,-z,max-page-size=16384$neon")
                environment("CARGO_PROFILE_RELEASE_STRIP", "symbols")
                environment("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1")
                commandLine("cargo", "build", "--release", "--lib", "-p", "yapadoo-android", "--target", target)
            }
            repo.get().file("target/$target/release/libyapadoo_android.so").asFile
                .copyTo(libraries.get().file("$abi/libyapadoo_android.so").asFile, overwrite = true)
        }
    }
}

val buildCore = tasks.register<BuildCore>("buildCore") {
    val system = System.getProperty("os.name").lowercase()
    val host = if ("windows" in system) "windows" else if ("mac" in system) "darwin" else "linux"
    val ending = if (host == "windows") ".cmd" else ""
    val compilers = androidComponents.sdkComponents.ndkDirectory.map { "$it/toolchains/llvm/prebuilt/$host-x86_64/bin" }
    targets.set(abis.associateWith { processors.getValue(it).first })
    linkers.set(compilers.map { folder -> abis.associateWith { "$folder/${processors.getValue(it).second}$oldestAndroid-clang$ending" } })
    repo.set(rootProject.layout.projectDirectory.dir("../.."))
    // Cargo knows best whether anything changed.
    outputs.upToDateWhen { false }
}

/** The license texts, which have to come with the app. */
abstract class CopyLicenses : DefaultTask() {
    @get:InputFiles abstract val texts: ConfigurableFileCollection
    @get:OutputDirectory abstract val assets: DirectoryProperty

    @TaskAction
    fun copy() = assets.get().file("licenses.txt").asFile.writeText(texts.joinToString("\n\n\n") { it.readText() })
}

val copyLicenses = tasks.register<CopyLicenses>("copyLicenses") {
    val repo = rootProject.layout.projectDirectory.dir("../..")
    texts.from(repo.file("NOTICE"), repo.file("LICENSE"), repo.file("vendor/tinyasr/LICENSE"))
}

extensions.configure<ApplicationAndroidComponentsExtension> {
    onVariants {
        it.sources.jniLibs?.addGeneratedSourceDirectory(buildCore, BuildCore::libraries)
        it.sources.assets?.addGeneratedSourceDirectory(copyLicenses, CopyLicenses::assets)
    }
}
