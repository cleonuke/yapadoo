<p align="center">
  <img src="docs/design/logo/icon.svg" width="112" alt="" />
</p>

<h1 align="center">Yapadoo</h1>

<p align="center"><strong>Talk. It types.</strong></p>

<p align="center">
  Hold a key, or a button on your phone. Say it, let go, and the words appear in whatever app you're using.<br />
  Free, open source, and your voice never leaves your device.
</p>

<p align="center">
  <a href="https://github.com/cleonuke/yapadoo/releases/latest"><img src="https://img.shields.io/github/v/release/cleonuke/yapadoo?style=flat-square&color=2b1259&label=version" alt="Newest version" /></a>
  <a href="https://github.com/cleonuke/yapadoo/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/cleonuke/yapadoo/ci.yml?style=flat-square&label=tests" alt="Test status" /></a>
  <img src="https://img.shields.io/badge/for-Mac%20%7C%20Windows%20%7C%20Linux%20%7C%20Android-2b1259?style=flat-square" alt="For Mac, Windows, Linux and Android" />
  <img src="https://img.shields.io/badge/languages-79-2b1259?style=flat-square" alt="79 languages" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-2b1259?style=flat-square" alt="GPL 3.0 license" /></a>
</p>

<p align="center">
  <a href="#install"><strong>Install</strong></a> ·
  <a href="#see-it">See it</a> ·
  <a href="#use-it">Use it</a> ·
  <a href="#questions">Questions</a> ·
  <a href="CONTRIBUTING.md">Contribute</a> ·
  <a href="docs/plan.md">Plan</a>
</p>

<p align="center">
  <img src="docs/images/demo.gif" width="720" alt="Demo: while the key is held, a small smiling icon listens. When the key is let go, the sentence appears in a note, first in English, then in Bangla." />
</p>

## Why Yapadoo

Most people talk much faster than they type. Dictation apps that make use of that tend to cost a monthly fee and send your voice to someone's server. Yapadoo does the work on your own computer or phone, with no account, no subscription and no limit on words.

| | |
|---|---|
| **Works in any app** | The text lands where your cursor is, and your clipboard is put back. |
| **79 languages** | English, Bangla, Hindi, Arabic, Spanish and more. You download only the ones you speak, about 30 to 40 MB each. |
| **Knows which one you're speaking** | Pick two or more, and it detects the language every time you talk. |
| **Learns from you** | Fix a word it got wrong in the history, and it remembers. |
| **Private** | It goes online only to download languages and look for new versions. Your voice and your words stay with you. |
| **Dictionary** | Add names and terms it should listen for. |
| **A style for each app** | Formal in email, casual in chats. It changes capitals and punctuation, never your words. |
| **Tidies up** | Leaves out “um” and repeated words, and starts a new line when you say “new line”. |
| **A history you control** | Search it, copy from it, delete it or turn it off. |
| **Levels** | Start as a Whisper, become a Yapper, and reach Yapadoo at 500,000 words. |

## See it

<table>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/home-dark.png" />
        <img src="docs/images/home-light.png" alt="The Home screen: level 5, Yapper, with words, time saved and day streak, with dictations in English and Bangla below" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/progress-dark.png" />
        <img src="docs/images/progress-light.png" alt="The Progress screen: level 5, Yapper, with the last seven days and most used words" />
      </picture>
    </td>
  </tr>
  <tr>
    <td align="center"><strong>Find anything you said</strong><br />Search, copy, correct or delete it</td>
    <td align="center"><strong>Watch your words add up</strong><br />Ten levels, from Whisper to Yapadoo</td>
  </tr>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/dictionary-dark.png" />
        <img src="docs/images/dictionary-light.png" alt="The Dictionary screen, with names to listen for and words learned from corrections" />
      </picture>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="docs/images/keys-dark.png" />
        <img src="docs/images/keys-light.png" alt="The Keys screen: a key for talking, a second one, and one for each language" />
      </picture>
    </td>
  </tr>
  <tr>
    <td align="center"><strong>Teach it your words</strong><br />Add names, or fix a mistake once</td>
    <td align="center"><strong>Pick any key</strong><br />One key, several, or a mouse button</td>
  </tr>
</table>

### On Android

A small button floats above your keyboard, in any app.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/android-dark.png" />
    <img src="docs/images/android-light.png" width="880" alt="The Android app. Above, the floating button: at rest, while it listens, and offering to undo or to redo in Bangla. Below, four screens: Home, Styles, Progress and the settings of the button." />
  </picture>
</p>

There are light and dark themes. Yapadoo is young, so expect rough edges.

## Install

| | Download | Needs |
|---|---|---|
| **Mac** | [Yapadoo-Mac.dmg](https://github.com/cleonuke/yapadoo/releases/latest/download/Yapadoo-Mac.dmg) | Apple or Intel chip |
| **Windows** | [Yapadoo-Windows.exe](https://github.com/cleonuke/yapadoo/releases/latest/download/Yapadoo-Windows.exe) | 64-bit Windows 10 or 11 |
| **Linux** | [.deb](https://github.com/cleonuke/yapadoo/releases/latest/download/Yapadoo-Linux.deb), [.rpm](https://github.com/cleonuke/yapadoo/releases/latest/download/Yapadoo-Linux.rpm) or [AppImage](https://github.com/cleonuke/yapadoo/releases/latest/download/Yapadoo-Linux.AppImage) | 64-bit, an X11 session |
| **Android** | [Yapadoo-Android.apk](https://github.com/cleonuke/yapadoo/releases/latest/download/Yapadoo-Android.apk) | Android 8 or later |

Older versions and checksums are on the [releases page](https://github.com/cleonuke/yapadoo/releases).

Yapadoo isn't signed by Apple or Microsoft yet, so Mac and Windows warn you the first time you open it.

### Mac

1. Open the `.dmg` and drag Yapadoo to Applications.
2. Run this in Terminal:

   ```bash
   xattr -dr com.apple.quarantine /Applications/Yapadoo.app
   ```

   Or try to open Yapadoo once, then go to **System Settings → Privacy & Security → Open Anyway**.
3. Open Yapadoo, choose your languages and turn on the microphone.
4. Allow Yapadoo to notice your key and type for you.

   **macOS 27.3 and later:** open **System Settings → Privacy & Security → System & App Protection Override**, click **+**, add Yapadoo and click **Override System Protections**. **Choose Apps** isn't enough, because macOS then hides your key from Yapadoo. If you already picked it, select Yapadoo, click **−** and add it again.

   **Older versions:** turn Yapadoo on in **System Settings → Privacy & Security → Accessibility**.

If your key does nothing afterwards, quit Yapadoo from the menu bar and open it again.

The permission in step 4 is a broad one. Apple warns that an app with it can see every window and every key you press. Yapadoo uses it to notice your shortcut and Esc, and to paste. You can check that in [keys.rs](apps/desktop/src/keys.rs) and [insert.rs](apps/desktop/src/insert.rs).

### Windows

1. Run the installer. If Windows warns you, choose **More info**, then **Run anyway**.
2. Choose your languages and try your first dictation.

Windows doesn't let Yapadoo type into apps that run as administrator.

### Linux

Install the `.deb` or `.rpm`, or make the AppImage executable and run it:

```bash
sudo apt install ./Yapadoo-Linux.deb
```

The AppImage updates itself. With the other two, you download new versions.

Under Wayland, the shortcut and pasting only reach some apps for now, so choose an X11 session when you log in. If your desktop has no tray, start Yapadoo again to open its window.

### Android

1. Open the `.apk` on your phone and allow your browser to install apps.
2. Open Yapadoo, choose your languages and allow the microphone.
3. Turn Yapadoo on in Android's Accessibility settings. That lets it show its button and type for you. If Android says the setting is restricted, open **App info** of Yapadoo, tap **⋮** and choose **Allow restricted settings**.

In some countries, Google Play Protect blocks every downloaded app that uses Accessibility, whatever it does with it. Yapadoo uses it to find the text box and the keyboard, and to type. You can check that in [TypingService.kt](apps/android/app/src/main/kotlin/app/yapadoo/TypingService.kt).

A button then floats above your keyboard. Tap it, talk, and tap ✓, or hold it while you talk. Drag it to where you like, or to the bottom to hide it for 10 minutes.

## Use it

On a computer:

| | Hold to talk |
|---|---|
| **Mac** | Right Option |
| **Windows** | Ctrl + Win |
| **Linux** | Ctrl + Shift + Space |

Talk while you hold the key, then let go. Esc cancels. In **Settings → Keys** you can choose any shortcut you like: one key, several together, or a middle or side button of your mouse. You can also add a second one, give each language its own, or press once to start and again to stop.

A letter or mouse button that you choose on its own does nothing else while Yapadoo is open. Caps Lock works on Windows only, because macOS and Linux don't let apps use it properly.

To have Yapadoo ready whenever your computer is, turn on **Open at login** in **Settings**. On Windows it's called **Start with Windows**, and on Linux **Start when I log in**.

New versions announce themselves with a small notice, once. **About** shows your version, looks for updates and installs them. With the `.deb` and `.rpm`, it opens the download instead.

## Questions

<details>
<summary><strong>Is it really free?</strong></summary>
<br />

Yes. There's no account, no subscription and no word limit. It's open source under the GPL 3.0.

</details>

<details>
<summary><strong>Does it need the internet?</strong></summary>
<br />

Only to download the languages you choose, and to look for new versions if you leave that on. Dictating works offline.

</details>

<details>
<summary><strong>Why does my computer warn me about it?</strong></summary>
<br />

Apple and Microsoft charge for the certificates that remove the warning, and Yapadoo doesn't have them yet. The code is all here, and GitHub builds the installers from it in the open.

</details>

<details>
<summary><strong>How accurate is it?</strong></summary>
<br />

The speech engine, TinyASR, reports 7.8% wrong words for English and 14.4% for Bangla on FLEURS, a public test. Accents and noise change that a lot. If it keeps missing a word of yours, add it to the **Dictionary**, or correct the dictation in **Home**.

</details>

<details>
<summary><strong>Can I mix two languages in one sentence?</strong></summary>
<br />

With English and Bangla, you can switch whenever you pause briefly. Without a pause, English words in a Bangla sentence often come out in Bangla letters. With other languages, each time you talk uses one language.

</details>

<details>
<summary><strong>Can I dictate passwords?</strong></summary>
<br />

Please don't while the history is on. Yapadoo doesn't recognize password boxes yet, so a password would be saved like any other text.

</details>

<details>
<summary><strong>Do the words appear while I talk?</strong></summary>
<br />

No, they appear when you let go of the key.

</details>

<details>
<summary><strong>Where are my words kept?</strong></summary>
<br />

In a file on your computer, and nowhere else. Turn off or clear the history whenever you like.

</details>

<details>
<summary><strong>My key does nothing. What now?</strong></summary>
<br />

On a Mac, check the permission in step 4 above, then quit Yapadoo from the menu bar and open it again. On Windows, apps that run as administrator don't pass the key on. On Linux, choose an X11 session when you log in. If that doesn't help, [tell us](../../issues).

</details>

<details>
<summary><strong>How do I remove it?</strong></summary>
<br />

To delete your settings, history and languages as well, open **Settings** and choose **Delete all my files** first. Yapadoo then closes, and you can uninstall it like any other app. On a Mac, drag it from Applications to the Trash. On Windows, the uninstaller offers to delete your files too.

</details>

## How it works

1. While you hold the key, the microphone records and the recognizer already works along.
2. With two or more languages, a small detector listens to the first two seconds and picks one. English and Bangla are checked again at every pause.
3. When you let go, "um" and "uh" are removed from English, and the text is pasted into the app you're in.

All of it is written in Rust. The windows are made with [Slint](https://slint.dev), which draws them directly. There is no web page or browser inside.

## Build it yourself

You need [Rust](https://rustup.rs). On Linux, also run `sudo apt install libasound2-dev libssl-dev libfontconfig1-dev`, or install the same packages of your system.

```bash
cargo run --release -p yapadoo-desktop
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains how the code is laid out, how to run the tests and how to make an installer.

## Contribute

Everyone is welcome to [report a bug, suggest something](../../issues) or [open a pull request](CONTRIBUTING.md). The [plan](docs/plan.md) says what comes next. If you like Yapadoo, a star helps others find it.

## License

Copyright © 2026–2027 [CleoNuke](https://github.com/cleonuke) and the Yapadoo contributors.

Yapadoo is free software under the [GNU General Public License, version 3](LICENSE). You can use, change and share it, and sell it too. If you share your own version, its code has to be open under the same license, and it has to keep the credit “Based on Yapadoo by CleoNuke”, as the [NOTICE](NOTICE) file says.

It includes other people's work, and every installer comes with the full list in `THIRD-PARTY.txt`. The speech engine [TinyASR](https://github.com/dkaraush/tinyasr) is under [Apache-2.0](vendor/tinyasr/LICENSE), Silero VAD is under MIT, [Slint](https://slint.dev) under the GPL 3.0, and the Hind Siliguri font under the [Open Font License](apps/desktop/ui/fonts/LICENSE).
