#!/usr/bin/env node
// Makes the pictures of the RoamKey window that the articles of the website
// show: website/media/windows/<name>.<language>.webp, one per language.
//
// The window is the real one. `ui_snapshot` (roamkey-gtk/examples) opens it
// invisibly with made-up computers and saves what it draws; no daemon runs
// and no configuration is read. The sources must be those of the version the
// texts of the website describe, in a directory of their own: this script
// edits them, so it refuses this working copy. Either a public version:
//
//   gh api repos/xanto-ai/roamkey/tarball/v<version> > src.tgz
//   mkdir src && tar xzf src.tgz -C src --strip-components 1
//   node docs/tour/shots.mjs --source src
//
// or, for texts about a version that is not public yet, a copy of this one:
//
//   mkdir /tmp/src
//   git ls-files -co --exclude-standard -z | rsync -a --from0 --files-from=- . /tmp/src/
//   node docs/tour/shots.mjs --source /tmp/src
//
//   --only window-allow,window-nine   some of the pictures
//   --lang en,ar                      some of the languages
//   --out <dir>                       write them elsewhere
//
// It edits ui_snapshot.rs: the sample computers get names a reader understands
// and the wallpapers of docs/tour/wallpapers. `window-transfer` is not a window
// of GTK but the one a Mac shows while files arrive; transfer.m draws its real
// rows. Needs rsvg-convert, magick, cwebp and, for transfer.m, clang.
import { execFile, execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs, promisify } from "node:util";
import { parallel } from "./encode.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, "../..");
const MOST = 120 * 1024; // bytes of one picture

// name: [screen of ui_snapshot, size, part of the window]
const HOST = [820, 540];
const SMALL = [400, 460];
const SHOTS = {
  "window-home": ["home", SMALL],
  "window-allow": ["host-pending-two", HOST],
  "window-drag-card": ["host-pending-dragging", HOST],
  "window-card-menu": ["host-pending-menu", HOST],
  "window-insert": ["host-dragging-insert", HOST],
  "window-three": ["host-three", HOST],
  "window-cross": ["host-pictures", HOST],
  "window-nine": ["host-eight", HOST],
  "window-menu": ["host-tile-menu", [820, 620]],
  "window-not-found": ["host-no-devices", HOST],
  "window-offline": ["host-offline-device", HOST],
  "window-unreachable": ["host-unreachable", HOST],
  "window-member": ["member-connected", SMALL],
  "window-member-waiting": ["member-waiting-for-host", SMALL],
  "window-choose-host": ["home-choose-host", SMALL],
  "window-stranger-host": ["home-stranger-host", SMALL],
  "window-host-offline": ["member-host-offline", SMALL],
  "window-handed-over": ["member-handed-over", SMALL],
  "window-permissions": ["permissions-none", [560, 380]],
  "window-clipboard-privacy": ["clipboard-privacy", [560, 440]],
  "window-general": ["settings-ask-before-join-on", null, "general"],
  "window-ask-before": ["settings-ask-before-join-on", null, "incoming"],
  "window-sharing": ["file-gates", null, "sharing"],
  "window-transfer": null, // see transfer()
};

/**
 * A drag or a menu ends when another window comes to the front, so these are
 * made one after the other, and again when it happened all the same.
 */
const ALONE = ["window-drag-card", "window-card-menu", "window-insert", "window-menu"];

const LANGUAGES = {
  en: "en", "zh-hans": "zh-Hans", "zh-hant": "zh-Hant", ja: "ja", ko: "ko", de: "de", fr: "fr", es: "es", "pt-br": "pt-BR",
  it: "it", nl: "nl", pl: "pl", ru: "ru", tr: "tr", ar: "ar", hi: "hi", id: "id", vi: "vi",
};

// The names in ui_snapshot.rs and what the pictures say instead. The
// operating system next to each name stays as it is there.
const NAMES = {
  "sample-design-studio": "Studio Mac", center: "Studio Mac", right: "MacBook", left: "Office PC", "far-right": "Linux Desk",
  below: "Linux Desk", "below-right": "Mac mini", "sample-office-pc": "Office PC", "sample-surface-laptop": "Travel PC", "sample-mac-mini": "Mac mini",
  "sample-linux-workstation": "Linux Desk", "sample-office-imac": "MacBook", "sample-gaming-desktop-windows": "Office PC",
  "sample-reception-pc": "Reception PC", "sample-studio-display-pc": "Travel PC", "sample-reception-imac": "MacBook",
};
const MANY = ["Office PC", "Linux Desk", "MacBook", "Travel PC", "Test Linux", "Mac mini", "Studio PC", "Build Linux"];
/** Which wallpaper each computer has: the host, FP_1 to FP_7, and the eight of `many_devices`. */
const PICTURES = {
  FP_LOCAL: "studio", FP_1: "macbook", FP_2: "office", FP_3: "meadow", FP_4: "night", FP_5: "harbor", FP_6: "dunes", FP_7: "office",
};
const MANY_PICTURES = ["office", "night", "macbook", "harbor", "forest", "dawn", "dunes", "meadow"];

const { values: opt } = parseArgs({
  options: {
    source: { type: "string" },
    only: { type: "string" },
    lang: { type: "string" },
    out: { type: "string", default: join(ROOT, "website/media/windows") },
  },
});
if (!opt.source) throw new Error("--source is missing: the unpacked sources of the public version");
const source = resolve(opt.source);
if (source === resolve(ROOT)) throw new Error("--source must not be this working copy");

function patch() {
  const file = join(source, "roamkey-gtk/examples/ui_snapshot.rs");
  let text = readFileSync(file, "utf8");
  if (text.includes("fn dress(")) return;
  const swap = (from, to) => {
    if (!text.includes(from)) throw new Error(`ui_snapshot.rs has no ${from}; it changed, adapt shots.mjs`);
    text = text.replaceAll(from, to);
  };
  for (const [from, to] of Object.entries(NAMES)) swap(`"${from}"`, `"${to}"`);
  swap(`&format!("sample-computer-{n:02}")`, `${JSON.stringify(MANY)}[usize::from(n - 1) % ${MANY.length}]`);
  // Sample apps of the clipboard list: "sample-notes" becomes "Notes".
  swap(`display_name: format!("sample-{name}")`, `display_name: name[..1].to_uppercase() + &name[1..]`);
  swap(`    (screen.build)()\n`, `    dress((screen.build)())\n`);
  // A computer that waits to be added is not connected, so its card shows the
  // colours it announces, not its wallpaper. Take them from the same picture.
  swap(`        wallpaper: None,\n        reachable: status`, `        wallpaper: announced(fingerprint),\n        reachable: status`);
  swap(`    first.wallpaper = Some(sample_wallpaper("wallpaper-cool.png"));\n`, "");
  swap(`    let mut first = waiting_approval`, `    let first = waiting_approval`);
  // Not exactly over the place where they land, so that its outline shows.
  swap(`drag_card(w, FP_5, (-1.0, 0.0))`, `drag_card(w, FP_5, (-0.95, 0.36))`);
  swap(`drag_tile(w, FP_3, (-0.45, -0.95))`, `drag_tile(w, FP_3, (-0.42, -0.72))`);
  swap(`    let texture = capture(&window, scale)?;\n`, `    if screen.name.contains("dragging") && !dragging(&window) {
        return Err("the drag has ended".into());
    }
    let texture = capture(&window, scale)?;\n`);
  text += `
/// Whether the outline of the place where the computer lands is there.
fn dragging(window: &gtk::Window) -> bool {
    descendants(window)
        .iter()
        .any(|w| w.has_css_class("arrangement-drop-target") && w.is_mapped())
}

const SHOTS: &[(&str, &str)] = &[${Object.entries(PICTURES).map(([k, v]) => `(${k}, "${v}")`).join(", ")}];

/// The colours that a computer announces.
fn announced(fingerprint: &str) -> Option<Thumb> {
    let dir = PathBuf::from(std::env::var_os("SHOTS_PICTURES").expect("SHOTS_PICTURES"));
    let (_, file) = SHOTS.iter().find(|(known, _)| *known == fingerprint)?;
    Some(thumb_of(&dir.join(format!("{file}.jpg"))).expect("wallpaper"))
}

/// Gives every computer in the window its wallpaper from SHOTS_PICTURES.
fn dress(window: gtk::Window) -> gtk::Window {
    let Ok(main) = window.clone().downcast::<MainWindow>() else {
        return window;
    };
    let dir = PathBuf::from(std::env::var_os("SHOTS_PICTURES").expect("SHOTS_PICTURES"));
    let mut wanted: Vec<(String, &str)> = SHOTS.iter().map(|(known, file)| ((*known).into(), *file)).collect();
    for (i, file) in ${JSON.stringify(MANY_PICTURES)}.into_iter().enumerate() {
        wanted.push((vec![format!("{:02x}", i + 1); 32].join(":"), file));
    }
    wanted.retain(|(fingerprint, _)| !tiles_of(&main, fingerprint).is_empty());
    for (fingerprint, file) in &wanted {
        let jpeg = std::fs::read(dir.join(format!("{file}.jpg"))).expect("wallpaper");
        main.handle_event(&FrontendEvent::WallpaperPicture {
            fingerprint: fingerprint.clone(),
            picture: Some(Picture::new(jpeg).expect("a small JPEG")),
        });
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while wanted
        .iter()
        .flat_map(|(fingerprint, _)| tiles_of(&main, fingerprint))
        .any(|tile| !tile.shows_picture())
    {
        assert!(std::time::Instant::now() < deadline, "pictures never came");
        glib::MainContext::default().iteration(true);
    }
    window
}
`;
  writeFileSync(file, text);
}

const start = promisify(execFile);
const run = (cmd, args, options = {}) => execFileSync(cmd, args, { stdio: ["ignore", "ignore", "inherit"], ...options });

/**
 * The rows of a picture of the settings window that make up one part of it.
 * Texts have different lengths in each language, so the place is found by
 * looking: cards are where the window's background is covered from edge to
 * edge, and a heading ends at the next empty band above it.
 */
function part(png, which) {
  const [width, height] = execFileSync("magick", ["identify", "-format", "%w %h", png], { encoding: "utf8" }).split(" ").map(Number);
  const grey = execFileSync("magick", [png, "-background", "white", "-flatten", "-colorspace", "Gray", "-depth", "8", "gray:-"], { maxBuffer: 1 << 28 });
  const at = (x, y) => grey[y * width + x];
  const page = at(20, Math.round(height / 2));
  const [left, right] = [124, width - 124];
  const covered = (y) => at(left, y) !== page && at(right, y) !== page;
  const empty = (y) => { for (let x = 30; x < width - 30; x++) if (at(x, y) !== page) return false; return true; };
  const cards = [];
  for (let y = 100, top = -1; y < height; y++) {
    if (covered(y)) { if (top < 0) top = y; } else if (top >= 0) { if (y - top > 60) cards.push([top, y]); top = -1; }
  }
  const above = (y) => {
    // Through the shadow of the card, the gap, and the heading.
    for (const skip of [false, true, false]) while (empty(y - 1) === skip) y--;
    return y - 16;
  };
  if (which === "general") return [0, cards[0][1] + 28];
  if (which === "incoming") {
    // The card after the connections; its heading is the one with "Authorize".
    const [top, bottom] = cards[3];
    return [above(top), bottom + 24];
  }
  // "sharing": the four switches above "Delete This Client" in the first connection.
  const [top, bottom] = cards[2];
  const lines = [];
  for (let y = top + 4; y < bottom - 24; y++) if (at(left + 6, y) < at(left + 6, y - 3) && at(left + 6, y) < at(left + 6, y + 3) && y - (lines.at(-1) ?? 0) > 10) lines.push(y);
  return [lines.at(-5) + 2, lines.at(-1)];
}

/** A text of notify.ftl about one file, as roamkey-i18n puts it together. */
function text(lang, key, values = {}) {
  const ftl = readFileSync(join(source, `roamkey-i18n/locales/${LANGUAGES[lang]}/notify.ftl`), "utf8");
  const [, message] = ftl.match(new RegExp(`^${key} =((?:.*)(?:\\n +.*)*)`, "m")) ?? [];
  const pattern = message?.includes("$count ->") ? message.match(/^ +\[1\] (.*)$/m)?.[1] : message?.trim();
  if (!pattern) throw new Error(`notify.ftl (${lang}) has no ${key}`);
  // Right-to-left texts keep names and sizes apart with invisible marks.
  const [open, close] = lang === "ar" ? ["\u2068", "\u2069"] : ["", ""];
  return pattern.replace(/\{ *\$(\w+) *\}/g, (_, name) => {
    if (!(name in values)) throw new Error(`${key} (${lang}) wants $${name}`);
    return open + values[name] + close;
  });
}

/**
 * The window a Mac shows while files arrive: one file on its way, one just
 * put into its folder. The messages are those of `Entry::message` in
 * roamkey/src/file_transfer/transfers.rs, in the way that window reads them.
 */
async function transfer(lang, png, work) {
  const action = (key) => ({ key, label: text(lang, `notify-window-${key}`) });
  const rows = [
    { state: "running", title: text(lang, "notify-receiving", { what: "Holiday.mov", name: "MacBook" }),
      detail: text(lang, "notify-window-received-of", { done: "742.6 MB", total: "1.2 GB" }), fraction: 742.6 / 1228.8, actions: [action("cancel")] },
    { state: "done", title: text(lang, "notify-window-done-folder", { what: "Poster.pdf", folder: "Design" }),
      detail: "", ttl: 6, actions: [action("reveal"), action("close")] },
  ];
  const lines = rows.map((row, i) => JSON.stringify({ op: "set", id: i + 1, rtl: lang === "ar", ...row }));
  // The accent colour and the fonts must not depend on the settings of this Mac.
  const done = start(join(work, "transfer"), [join(work, "macbook.png"), png, "-AppleAccentColor", "4", "-AppleLanguages", `(${LANGUAGES[lang]})`]);
  done.child.stdin.end(lines.join("\n") + "\n");
  await done;
}

const names = opt.only?.split(",") ?? Object.keys(SHOTS);
const langs = opt.lang?.split(",") ?? Object.keys(LANGUAGES);
for (const n of names) if (!(n in SHOTS)) throw new Error(`unknown: ${n}; there are ${Object.keys(SHOTS)}`);
for (const l of langs) if (!LANGUAGES[l]) throw new Error(`unknown language: ${l}`);

const target = process.env.CARGO_TARGET_DIR ?? join(source, "target");
if (names.some((n) => SHOTS[n])) {
  patch();
  run("cargo", ["build", "-q", "-p", "roamkey-gtk", "--example", "ui_snapshot"], { cwd: source });
}
const work = mkdtempSync(join(tmpdir(), "roamkey-shots-"));
try {
  for (const file of readdirSync(join(HERE, "wallpapers")).filter((f) => f.endsWith(".svg"))) {
    const png = join(work, file.replace(".svg", ".png"));
    run("rsvg-convert", ["-w", "640", "-h", "400", join(HERE, "wallpapers", file), "-o", png]);
    run("magick", [png, "-quality", "92", png.replace(".png", ".jpg")]);
  }
  if (names.includes("window-transfer")) {
    run("clang", ["-fobjc-arc", "-fblocks", "-I", join(source, "roamkey/src/file_transfer"), join(HERE, "transfer.m"), "-o", join(work, "transfer"),
      ...["AppKit", "CoreImage", "CoreText", "QuartzCore"].flatMap((name) => ["-framework", name])]);
  }
  mkdirSync(opt.out, { recursive: true });
  let bytes = 0;
  for (const name of names) {
    const [screen, size, which] = SHOTS[name] ?? [];
    const make = async (lang) => {
      const png = join(work, `${name}.${lang}.png`);
      const webp = join(opt.out, `${name}.${lang}.webp`);
      const snapshot = (tries) => start(join(target, "debug/examples/ui_snapshot"), [screen, png, ...(size ?? []).map(String), "--lang", LANGUAGES[lang]],
        { env: { ...process.env, SHOTS_PICTURES: work } }).catch((e) => {
        if (tries > 1 && e.stderr?.includes("the drag has ended")) return snapshot(tries - 1);
        throw e;
      });
      await (screen ? snapshot(10) : transfer(lang, png, work));
      if (which) {
        const [top, bottom] = part(png, which);
        await start("magick", [png, "-crop", `x${bottom - top}+0+${top}`, "+repage", png]);
      }
      await start("cwebp", ["-quiet", "-q", "82", "-alpha_q", "100", "-m", "6", png, "-o", webp]);
      const got = statSync(webp).size;
      if (got > MOST) throw new Error(`${webp} has ${got} bytes, more than ${MOST}`);
      bytes += got;
    };
    if (ALONE.includes(name)) for (const lang of langs) await make(lang);
    else await parallel(langs, make);
    console.log(`${name}: ${langs.length} languages`);
  }
  console.log(`${(bytes / 1e6).toFixed(1)} MB in ${opt.out}`);
} finally {
  rmSync(work, { recursive: true, force: true });
}
