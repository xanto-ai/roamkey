# README animations

The sources of the animations in [`docs/assets/tour`](../assets/tour). To make
all of them again, from the repository root:

```sh
node docs/tour/build.mjs
```

Each one is written as `<name>.<en|zh>.webp`, with one still picture next to it
as `<name>.<en|zh>.jpg`. `languages` and the animations for the articles exist
only once, without a language.

| Name | Shows | Picture |
|---|---|---|
| `hero` | One keyboard and mouse on three computers | Illustration |
| `setup` | Make This the Host, then drag the cards of two computers into the arrangement | Real window |
| `arrange` | Dragging tiles to a free place and onto each other | Real window |
| `clipboard` | Text copied on a Mac, pasted on a PC | Illustration |
| `files` | Files copied on a Mac, pasted on another Mac | Illustration |
| `handover` | A controlled computer becomes the host | Real window |
| `languages` | The host window in eight languages, then dark | Real window |

For the articles of the website, 960×540. There are no words in the picture,
so each exists only once, as `<name>.webp` and `<name>.jpg`. All of them are
illustrations.

| Name | Shows |
|---|---|
| `grid-nine` | Three computers become five and then nine; the pointer crosses their shared edges |
| `mac-windows` | One keyboard and mouse on a Mac and a PC |
| `three-systems` | A laptop, a PC and a Linux computer; the one in the middle has the keyboard and mouse |
| `switch-box` | Two computers on a switch box, then on RoamKey |
| `any-mouse` | An ordinary mouse, a vertical one and a touchpad take turns |
| `one-desk` | Three sets of keyboard and mouse become one |
| `local-only` | The links between the computers are locked and stay in the house |
| `clipboard-direction` | One direction of the clipboard is switched off, the other goes on |
| `drag-file` | A file is dragged into a folder of the computer next to it |
| `files-background` | The same with a larger file: something else is typed until it is there, and a small window shows its progress |
| `check-connection` | Four things to check when two computers do not connect |
| `terminal-commands` | Three commands typed into a terminal (command names only) |
| `config-file` | A changed `position` in the configuration moves a computer (the file's own text only) |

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

- macOS with the libraries needed to build RoamKey (see the main README). The
  build uses `CARGO_TARGET_DIR` if it is set.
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
   window), `pair.js` the two desktops of `clipboard` and `files`, and `desk.js`
   and `marks.js` the computers, keyboards and signs of the article animations.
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

## Window pictures for the articles

`shots.mjs` makes the still pictures of the RoamKey window,
`website/media/windows/<name>.<language>.webp`, in all 18 languages. It needs
the sources of the version the texts of the website describe, in a directory
of their own, not this working copy. For a public version:

```sh
gh api repos/xanto-ai/roamkey/tarball/v<version> > src.tgz
mkdir src && tar xzf src.tgz -C src --strip-components 1
node docs/tour/shots.mjs --source src
```

For texts about a version that is not public yet, copy this one:

```sh
mkdir /tmp/src
git ls-files -co --exclude-standard -z | rsync -a --from0 --files-from=- . /tmp/src/
node docs/tour/shots.mjs --source /tmp/src
```

`--only window-allow,window-nine`, `--lang en,ar` and `--out <dir>` work as
above. The script edits `ui_snapshot.rs` in that directory to give the sample
computers names and wallpapers, and to leave a dragged tile a little beside
the place where it lands. The pictures are twice as large as they are shown,
and none may exceed 120 KB.

`window-transfer` is the window a Mac shows while files arrive. `transfer.m`
compiles the real one, `roamkey/src/file_transfer/window.m`, and draws its
rows into a file without opening a window; the texts come from `notify.ftl`.
Only the blurred background behind the rows is an imitation, because macOS
draws it for windows on the screen only.

## Changing the text

The captions are at the top of each file in `scenes/`, in English and
Simplified Chinese. The texts inside the RoamKey window come from the
application's own translations.
