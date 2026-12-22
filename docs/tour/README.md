# README animations

The sources of the animations in [`docs/assets/tour`](../assets/tour). To make
all of them again, from the repository root:

```sh
node docs/tour/build.mjs
```

Each one is written as `<name>.<en|zh>.webp`, with one still picture next to it
as `<name>.<en|zh>.jpg`. `languages` exists only once, without a language.

| Name | Shows | Picture |
|---|---|---|
| `hero` | One keyboard and mouse on three computers | Illustration |
| `setup` | Make This the Host, then Allow two computers | Real window |
| `arrange` | Dragging tiles to a free place and onto each other | Real window |
| `clipboard` | Text copied on a Mac, pasted on a PC | Illustration |
| `files` | Files copied on a Mac, pasted on another Mac | Illustration |
| `handover` | A controlled computer becomes the host | Real window |
| `languages` | The host window in eight languages, then dark | Real window |

## Options

```sh
node docs/tour/build.mjs --only setup,arrange --lang en   # some of them
node docs/tour/build.mjs --only hero --preview /tmp/look  # 8 single frames, nothing encoded
node docs/tour/build.mjs --only hero --lang en --preview /tmp/look --at 2.1,4.8
```

`--out <dir>` writes the results elsewhere, and `--frames <dir>` keeps the
frames of each animation. The directories for `--preview` and `--frames` must
exist. Everything else goes to a temporary directory that is removed at the
end.

## Requirements

- macOS with the libraries needed to build RoamKey (see the main README).
- Node 22 or newer. No npm packages are used.
- `cwebp` and `webpmux` (Homebrew `webp`), `magick` (`imagemagick`) and `rsvg-convert`
  (`librsvg`).
- Chrome's headless shell as installed by Playwright, or Google Chrome. Set
  `CHROME` to use another one.

## How it works

1. **The RoamKey window is never drawn by hand.** The `ui_tour` example in
   `roamkey-gtk/examples` opens the real main window invisibly, clicks its real
   buttons, answers the requests with the events the daemon would send, and
   saves 15 frames per second together with the pointer's position. No daemon
   runs and no configuration is read. The computers are made up, and the
   addresses are from the range reserved for documentation (192.0.2.x).
2. `stage.html` shows one scene of `scenes/`. A scene is a function of time:
   `render(seconds)` always draws the same picture for the same value.
   `lib.js` has the shared parts (pointer, captions, keycaps, the recorded
   window) and `pair.js` the two desktops of `clipboard` and `files`.
3. `build.mjs` takes a picture of every frame with Chrome and lets the last
   ones dissolve into the first.
4. `encode.mjs` stores, for each frame, every block that differs at all from
   the frame before. `img2webp` is not used because it skips small differences,
   which leaves pale squares of older frames on flat areas.
5. `compare.js` then decodes the finished animation in Chrome and compares each
   picture with its original. The build stops when more than 1.2% of the flat
   areas of any picture are visibly off.

The desktops, their programs and the wallpapers in `wallpapers/` are drawn for
these animations; nothing is taken from Apple or Microsoft.

## Changing the text

The captions are at the top of each file in `scenes/`, in English and
Simplified Chinese. The texts inside the RoamKey window come from the
application's own translations.
