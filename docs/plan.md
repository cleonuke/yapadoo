# Plan

1. **Test and decide.** Done, except for testing with real microphone recordings.
2. **Desktop app.** Hold a hotkey, speak, and the text is pasted into the active app, on Windows, Mac and Linux. Includes a language picker that downloads models on demand. The screens follow [docs/design](design/README.md).
3. **Android.** A Kotlin app on the same core, in [apps/android](../apps/android/README.md). It is built and being tested.
4. **Post-processing and styles, the update after 0.3.0.** Text is tidied before it is pasted, in a style that can differ for each app. See below.

## Post-processing and styles

Planned, not built. The rules belong in `yapadoo-core`, so that every platform gets the same result. Everything is plain rules: no AI model, no download, no added wait, and it works offline. Yapadoo never rewrites what you said in other words.

**Cleanup.** A "Post-processing" page under Settings, with a switch for each part:

- **Remove filler words.** "um" and "uh" are already removed in English. This adds repeated words ("the the") and a list for Bangla.
- **Spoken commands.** Saying "new line" or "new paragraph" starts one. This must not change sentences that only mention the words.

**Styles.** They change capitals and punctuation, never words:

| Style | Capitals | Punctuation |
|---|---|---|
| Formal | Yes | All of it, as today |
| Casual | Yes | Fewer commas, and no period at the end |
| Very casual | No, except for names in the Dictionary | As in Casual |

Styles mostly affect English. Bangla has no capitals, so only the punctuation changes there.

**Each app its own style.** There are four groups: Personal, Work, Email and Other. Each has a default style, which can be changed, and any app can be moved to another group. Common apps start in the right one. Formal is the default everywhere, so nothing changes until someone picks another style.

Yapadoo looks at which app is in front when a dictation starts: its program on Windows and Mac, its window class on X11, and its package name on Android. It can't see which website is open in a browser, so a browser counts as one app. Wayland may not tell at all, and then the style of Other applies.

The history keeps the text that was pasted, and learning from corrections must not take a style's changes for mistakes.

## Decisions

- **Build new instead of forking Dictor.** Dictor only offers English and Russian.
- **One Rust core** (`yapadoo-core`) for every platform. [Slint](https://slint.dev) for the desktop app, so that it has no browser inside, and Kotlin for Android.
- **Cleanup only removes sounds that are never words** ("um", "uh"), and only in English, until the post-processing update. There is no AI rewriting.
- **Only download what the user picks.** On first run the user chooses their languages, and the app downloads just those models, plus the shared language detector (4 MB). The detector stays off while only one language is chosen. They can add or remove languages later.
- **Language detection** uses TinyASR's `tinylid`, limited to the languages the user has chosen. Between English and Bangla, the Bangla model decides instead: it writes English in Latin letters or not at all. On 200 clips of Indian-accented English, `tinylid` took 34 for Bangla, and this takes 4. A hotkey for each language stays available as an override.
- **The text appears when you let go of the key,** not while you speak. Until then an icon shows that Yapadoo is listening.
- **History and levels stay on the device.** The history is on by default and can be turned off or deleted at any time. The word count behind the levels is only a number, so it carries on without the history. There are 10 levels, from Whisper to Yapadoo at 500,000 words.

## Known limits

- Only English and Bangla can take turns in one dictation, and only at a pause of about 0.3 seconds. Without a pause, English words in a Bangla sentence often come out in Bangla letters. With other languages, the first two seconds of speech decide for the whole dictation.
- Bangla is less accurate than English. TinyASR reports a 14.4% word error rate on FLEURS, against 7.8% for English.
- Starting a new dictation within about a second of the last one can miss its first words, because the last text is still being pasted.
- **The keys** default to Right Option on Mac and Ctrl + Win on Windows, which needs listening to the keyboard. X11 can't register keys like those, so Linux uses Ctrl + Shift + Space. All can be changed.
- On Linux, the shortcut and pasting need an X11 session. Wayland needs its own way of doing both, through desktop portals.
- Yapadoo doesn't recognize password boxes yet, so a dictated password is saved in the history like any other text. A check is planned for Mac and Windows.
- We haven't tested accents, background noise, names or real microphone recordings yet.
