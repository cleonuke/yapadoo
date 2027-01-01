# Yapadoo design

Approved on 2026-12-31. These were the reference screens up to version 0.2.

Since 0.3.0, the layout follows the Android app: Home, Dictionary and Progress at the top of the sidebar, Settings and About at the bottom, and Languages, Keys and History as pages under Settings. The code in `apps/desktop/ui` is right where the two differ. The setup, the listening pill, the levels and the logo are still as shown here.

- `screens/` holds every screen, each in light and dark (`HomeDark.dc.html` is the dark `Home.dc.html`). They are design canvas files, so read them for exact text, sizes and behavior. They don't run on their own in a browser.
- `generate.py` writes everything in `screens/`. Change that file and run it again, rather than editing the screens by hand.
- `logo/` holds the final logo, icon and wordmarks.

| Screen | Mac | Windows | Linux |
|---|---|---|---|
| Dictating, with the menu | `Main` | `WinMain` | `LinMain` |
| Setup | `FirstRun` | `WinFirstRun` | `LinFirstRun` |
| Settings: General, Languages, Keys, Words | `Settings` | `WinSettings` | `LinSettings` |
| Progress | `Home` | `WinHome` | `LinHome` |
| History | `History` | `WinHistory` | `LinHistory` |
| Every message in the listening pill | `BarStates` | `WinStates` | `LinStates` |

Android has `Android` (the listening icon above the keyboard) and `AndroidApp` (Progress and History).

## Look

The main design is the same on every system. Only what a system needs is different, such as window buttons, menus and key names.

| | Light | Dark |
|---|---|---|
| Page | `#ffffff` | `#000000` (AMOLED black) |
| Sidebar | `#f4f4f3` | `#0f0f0f` |
| Group | `#fafafa` | `#0f0f0f` |
| Text | `#171717` | `#f3f3f3` |
| Secondary text | `#646464` | `#a3a3a3` |
| Line | `#e3e3e1` | `#232323` |
| Control border | `#8b8b89` | `#707070` |
| Accent | `#2b1259` | `#cdb8ff` |
| Text on accent | `#ffffff` | `#2b1259` |
| Focus ring | `#8a63e6` | `#a88bf5` |
| Destructive | `#b3261e` | `#ff8a80` |

Text uses the system's own font, with Hind Siliguri for Bangla. Appearance can follow the system, or be light or dark. When the system asks for reduced motion, nothing moves.

## Dictating

- Hold the key, talk, let go. Only the listening icon shows while talking, never live words. The text goes into the text box at the end.
- The y's mouth moves while it listens, and its eyes close while it types.
- Esc cancels and types nothing. Keys also offers "Press once to start, again to stop".
- Default keys: Right Option on Mac, Ctrl + Win on Windows, Ctrl + Shift + Space on Linux.

## Levels

Levels go by total words dictated. A switch in General turns them off.

| Level | Name | Words |
|---|---|---|
| 1 | Whisper | 0 |
| 2 | Murmur | 100 |
| 3 | Small Talk | 1,000 |
| 4 | Chatty | 5,000 |
| 5 | Yapper | 10,000 |
| 6 | Big Yapper | 25,000 |
| 7 | Storyteller | 50,000 |
| 8 | Nonstop | 100,000 |
| 9 | Unmuted | 250,000 |
| 10 | Yapadoo | 500,000 |

The logo's y fills from the tail up, from the current level's word count to the next one's. A new level shows briefly in the listening pill.

## Stats

- Words this week and words on the best day need a count per day. It starts with the version that adds it, and it stays when history is off or cleared.
- Estimated time saved is `words / 40 - words / 150` minutes: typing at 40 words a minute against speaking at 150. Always label it as an estimate.
- Most used words come from saved history, without common words such as "the" and "and".
- Share makes an image of the level. The person chooses whether it includes their most used words.

## History

- It keeps every dictation, only on the device. It is on by default, and setup has a checkbox for it.
- Search, copy, delete one with Undo, and clear all after a confirmation.
- Turning it off asks whether to keep or delete what is saved, or cancel. With history off, only word counts are kept.
- Clearing history empties the most used words. The level stays.
- Promise nothing about password boxes until the app can recognize them and that has been tested.

## Still to check on real computers

- The system fonts on Mac and Windows. The screens were only checked with substitute fonts.
- The floating listening icon on Linux with GNOME on Wayland, which may not allow it.
