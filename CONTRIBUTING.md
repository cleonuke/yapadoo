# Contributing to Yapadoo

Thanks for helping. Bug reports, ideas and pull requests are all welcome, and so are people who have never contributed to open source before. Be kind to each other.

## Report a bug or suggest something

[Open an issue](../../issues/new/choose). For a security problem, follow [SECURITY.md](SECURITY.md) instead.

## Change the code

1. For anything bigger than a small fix, open an issue first, so we can agree on it before you spend time.
2. Fork the repo and make a branch.
3. Make your change, with a test if it can have one.
4. Run the checks below.
5. Open a pull request. The tests run on Windows, Mac and Linux, and the maintainer reviews and merges.

Nobody can push to `main` directly.

### Where things are

| | |
|---|---|
| `crates/yapadoo-core` | Recognizing speech, detecting the language, cleaning up the text, counting words |
| `crates/yapadoo-cli` | A command line tool for trying the core |
| `crates/yapadoo-store` | History, word counts and learned words on the device |
| `crates/yapadoo-android`, `apps/android` | The [Android app](apps/android/README.md) |
| `apps/desktop/src` | The app: keys, microphone, pasting, history, settings |
| `apps/desktop/ui` | The windows, in [Slint](https://slint.dev) |
| `docs/design` | The approved design. Follow it for anything people see |
| `vendor/tinyasr` | The speech engine, [with small changes](vendor/tinyasr/VENDORED.md) |

### Run it

You need [Rust](https://rustup.rs), and on Linux the packages `libasound2-dev libssl-dev libfontconfig1-dev`.

```bash
cargo run -p yapadoo-desktop
```

To try only the recognizer, with a mono, 16 kHz, 16-bit WAV file:

```bash
scripts/get-models.sh
cargo run --release -p yapadoo-cli -- tests/audio/4507-16021-0012.wav --lang en
```

### Check it

```bash
scripts/get-models.sh
cargo fmt -p yapadoo-core -p yapadoo-cli -p yapadoo-desktop
cargo clippy --workspace --all-targets
cargo test --workspace --release
```

If you changed how keys, the microphone or pasting work, say in the pull request which systems you tried it on.

### Make an installer

You also need [Node.js](https://nodejs.org), which collects the licenses of everything inside.

```bash
cargo install cargo-packager --version 0.11.8 --locked
cargo build --release -p yapadoo-desktop
node scripts/notices.mjs apps/desktop/THIRD-PARTY.txt
cargo packager --release -p yapadoo-desktop -f nsis    # Windows. On a Mac: app,dmg. On Linux: deb,appimage
```

It lands in `target/release`. [desktop.yml](.github/workflows/desktop.yml) has the steps for the official ones.

## Publish a release

For maintainers:

1. Set the new version in `apps/desktop/Cargo.toml` and describe it in `docs/release-notes.md`.
2. Merge that, then push a tag such as `v0.2.0` from `main`. GitHub builds the installers and publishes them.

Installed apps find the new version by themselves, once this is set up under **Settings → Secrets and variables → Actions**:

- **A key that signs updates.** Create it once with `npx @tauri-apps/cli@2 signer generate --ci -w yapadoo.key`, whose signatures the updater understands. The contents of `yapadoo.key` become the secret `UPDATE_PRIVATE_KEY`, and those of `yapadoo.key.pub` the variable `UPDATE_PUBLIC_KEY`. Keep a safe copy of `yapadoo.key`: without it, installed apps can't be updated anymore. Never commit it.
- **A key that signs the Android app.** Create it once with `keytool -genkeypair -keystore yapadoo.keystore -alias yapadoo -keyalg RSA -keysize 4096 -validity 20000 -dname CN=Yapadoo`. The output of `base64 yapadoo.keystore` becomes the secret `ANDROID_KEYSTORE`, and its password the secret `ANDROID_KEYSTORE_PASSWORD`. Keep a safe copy of both: Android only updates an app that has the same signature. Set the new version in `apps/android/app/build.gradle.kts` too.
- **A public place for the files.** If this repository is public, releases go here. If it's private, create a public repository with at least a README, and put its name, such as `someone/yapadoo-downloads`, in the variable `DOWNLOADS_REPO`. Publishing there needs the secret `DOWNLOADS_TOKEN`, a fine-grained token that can write the contents of that repository only.

Apps built before this was set up have to be replaced by hand once.

## License

What you contribute is licensed under the [GNU General Public License, version 3](LICENSE), with the credit term in [NOTICE](NOTICE), like the rest of Yapadoo. The speech engine in `vendor/tinyasr` keeps its own license, Apache-2.0.
