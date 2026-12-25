// Animated WebP out of single frames, without ghosts.
//
// img2webp leaves out changes it considers too small to see, and those add
// up: after a large change, pale squares and outlines of the old picture
// stay behind on flat areas. Here every frame replaces the whole rectangle
// that differs from the frame before, down to the last bit, so nothing of
// an older frame can remain in it.
import { execFile } from "node:child_process";
import { statSync } from "node:fs";
import { availableParallelism } from "node:os";
import { promisify } from "node:util";

const run = promisify(execFile);

/** Calls `work` for every item, as many at a time as there are processors. */
export async function parallel(items, work) {
  const results = [];
  let next = 0;
  const worker = async () => {
    while (next < items.length) {
      const i = next++;
      results[i] = await work(items[i], i);
    }
  };
  await Promise.all(Array.from({ length: availableParallelism() }, worker));
  return results;
}

/**
 * Writes `after` to `target` with every block of 8 by 8 pixels that is the
 * same in both pictures left transparent, and returns the smallest rectangle
 * (with even coordinates) around the others.
 *
 * Lossy compression mixes neighbouring blocks, transparent or not. So the
 * colours are kept for one more block around the changed ones; the rest,
 * which is never seen, becomes one even colour that takes no room.
 */
async function changes(before, after, target, [width, height]) {
  // A side that is no multiple of 8, such as 540, is filled up to whole
  // blocks; otherwise the blocks and the even coordinates come out wrong.
  const [columns, rows] = [Math.ceil(width / 8), Math.ceil(height / 8)];
  const large = ["-scale", `${columns * 8}x${rows * 8}!`];
  const filled = ["-alpha", "off", "-background", "black", "-gravity", "NorthWest", "-extent", `${columns * 8}x${rows * 8}`];
  const { stdout } = await run("magick", [after, ...filled, "-write", "mpr:after",
    before, ...filled, "-compose", "difference", "-composite", "-separate", "-evaluate-sequence", "max",
    // Averaging a block keeps even a single changed value above zero.
    "-scale", `${columns}x${rows}!`, "-threshold", "0", "-write", "mpr:small", ...large, "-write", "mpr:changed",
    // The black border makes sure that "nothing changed" is what gets trimmed.
    "-bordercolor", "black", "-border", "8", "-print", "%@", "+delete",
    "mpr:small", "-morphology", "Dilate", "Square", ...large, "-write", "mpr:kept", "+delete",
    "(", "mpr:after", "-scale", "1x1!", ...large, ")", "mpr:after", "mpr:kept", "-compose", "over", "-composite",
    "mpr:changed", "-compose", "copy-opacity", "-composite", "-define", "png:color-type=6", target]);
  const [w, h, x, y] = stdout.match(/\d+/g).map(Number);
  // The filling is cut off again.
  return [x - 8, y - 8, Math.min(w, width - (x - 8)), Math.min(h, height - (y - 8))];
}

/** A frame that stays this long is stored whole and in better quality. */
const LONG = 600;

/**
 * `steps` are `[png, milliseconds]`; neighbours must differ. Each change is
 * stored without loss unless that takes much more room.
 */
export async function encode(steps, size, target, quality) {
  const frames = await parallel(steps, async ([png, ms], i) => {
    const whole = i === 0 || ms >= LONG;
    const part = whole ? png : png.replace(".png", ".part.png");
    const rect = !whole ? await changes(steps[i - 1][0], png, part, size) : [0, 0, ...size];
    const crop = ["-quiet", "-mt", "-crop", ...rect.map(String)];
    const [exact, lossy] = [png.replace(".png", ".l.webp"), png.replace(".png", ".y.webp")];
    await run("cwebp", [...crop, "-lossless", "-z", "8", part, "-o", exact]);
    await run("cwebp", [...crop, "-q", String(whole ? 94 : quality), "-m", "6", "-sharp_yuv", "-exact", part, "-o", lossy]);
    const best = statSync(exact).size <= statSync(lossy).size * 1.3 ? exact : lossy;
    return ["-frame", best, `+${ms}+${rect[0]}+${rect[1]}+0+b`];
  });
  await run("webpmux", [...frames.flat(), "-loop", "0", "-bgcolor", "255,18,54,80", "-o", target]);
}
