// Runs in the browser: compares every picture of a finished animation with
// the frame it was made from. Returns the worst values over all frames.
//
// A pixel is flat when nothing near it in the original has another colour;
// that is where a leftover of an older frame would be seen. Lossy
// compression by itself only disturbs the surroundings of an edge.
const RADIUS = 9;
const OFFSETS = [2, 5, RADIUS];
const VISIBLE = 3; // of 255, in any channel

export async function compare(animation, frames) {
  const data = await (await fetch(animation)).arrayBuffer();
  const decoder = new ImageDecoder({ type: "image/webp", data });
  await decoder.tracks.ready;
  await decoder.completed;
  const count = decoder.tracks.selectedTrack.frameCount;
  if (count !== frames.length) throw new Error(`${count} pictures, ${frames.length} expected`);
  const pixels = (image, width, height) => {
    const context = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true });
    context.drawImage(image, 0, 0);
    return new Uint32Array(context.getImageData(0, 0, width, height).data.buffer);
  };
  const channel = (p, c) => (p >>> (8 * c)) & 255;
  const worst = { flatShare: 0, flatMost: 0, average: 0, frame: -1 };
  for (let i = 0; i < count; i++) {
    const original = await createImageBitmap(await (await fetch(frames[i])).blob());
    const { width, height } = original;
    const { image } = await decoder.decode({ frameIndex: i });
    const [a, b] = [pixels(original, width, height), pixels(image, width, height)];
    image.close();
    let [flat, off, sum] = [0, 0, 0];
    for (let y = RADIUS; y < height - RADIUS; y++) {
      for (let x = RADIUS; x < width - RADIUS; x++) {
        const at = y * width + x;
        let difference = 0;
        for (let c = 0; c < 3; c++) difference = Math.max(difference, Math.abs(channel(a[at], c) - channel(b[at], c)));
        sum += difference;
        const same = (step) => a[at] === a[at - step] && a[at] === a[at + step];
        if (!OFFSETS.every((o) => same(o) && same(o * width) && same(o * width + o) && same(o * width - o))) continue;
        flat++;
        if (difference > VISIBLE) off++;
        worst.flatMost = Math.max(worst.flatMost, difference);
      }
    }
    worst.average = Math.max(worst.average, sum / (width * height));
    if (off / flat > worst.flatShare) Object.assign(worst, { flatShare: off / flat, frame: i });
  }
  return { count, ...worst };
}
