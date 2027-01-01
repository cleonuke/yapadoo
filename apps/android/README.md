# Yapadoo for Android

Tap the y above your keyboard, talk, tap ✓, and your words are typed. Or hold it while you talk. Works in any app, on Android 8 and later.

- `app/src/main/kotlin` is the app. `TypingService` and `Bar` are the floating button, `ui` is the screens.
- `crates/yapadoo-android` is the Rust side: recognizing speech, settings, history and word counts. `Core.kt` calls it.

## Build it

You need the Android SDK with NDK 28.2.13676358, JDK 17 or later, and Rust with the phone targets:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
./gradlew assembleRelease
```

The APK lands in `app/build/outputs/apk/release`. For an emulator on a PC, add the target `x86_64-linux-android` and pass `-Pabis=x86_64`. Without `YAPADOO_KEYSTORE` and `YAPADOO_KEYSTORE_PASSWORD`, the APK is signed with your computer's debug key. Android only updates an app that has the same signature.

`test/try.py` uses the app in an emulator like a person would. The workflow `android.yml` runs it on three versions of Android.

## How it works

- **Typing needs an accessibility service,** because only those can put text into other apps. On Android 13 and later it types through the connection a keyboard uses. Before that it replaces the text of the box, which drops formatting.
- **Passwords:** the button hides in boxes that say they hold a password. An app that doesn't mark them can't be recognized.
- **Updates:** signed builds look for `android.json` in the newest release once a day, tell about a new version with one quiet notification, and install it after a tap. Copies from a store leave that to the store.
- **Styles:** each dictation is written in the style of the app it goes to, which the keyboard connection names. The manifest asks to see apps with an icon, only to show their names.
- **Memory:** the speech models are loaded when a dictation starts and dropped after a minute without one.
- **Advanced Protection** in Android 17 may block accessibility services that Google hasn't verified. We haven't tested that.

## Different from the design

`docs/design` shows the desktop app. Android has its own screens in the same colors: three tabs (Home, Dictionary and Progress), and settings as short pages. Android doesn't allow a button inside other keyboards, so it floats above them:

- Tap it to talk hands-free, with ✓ to type and ✕ to throw it away. Hold it to talk until you let go.
- Drag it to either edge, or to the bottom to hide it for ten minutes.
- Settings > Floating button has four sizes, and can shrink it when it isn't used.

Android's own font is used for Bangla.
