// The example the demo wall plays by itself when nobody has touched it for a
// while. It shows the wall growing, the way the product places computers
// around the host:
//
//   act 1, three computers   the pointer crosses to the right, something is
//                            typed there, the host's note is copied and
//                            pasted on the left;
//   act 2, five              one appears below and one above; the pointer
//                            goes down, pastes and comes back;
//   act 3, nine              the four corners appear; the pointer goes to a
//                            corner and returns the way it came;
//   then back to three, the notes as they were, and again.
//
// On a slow computer (`small`) there is only act 1, with three computers.
//
// The pointer only ever moves to a computer that shares an edge with the one
// it is on, first to that edge and then across it, as a hand would move it.
// Nothing here touches the page: the stage hands in the few things an example
// needs (the Player below) and runs the steps it is given. `script` is a plain
// list, so the unit tests can walk it.

import type { ComputerId, LayoutSize } from '../data/demo.ts';
import { DIRECTIONS, neighbor, route } from './model.ts';

export type Act = 'copy' | 'paste';

/** What the stage lets an example do. Places are 0 to 1 on a screen. */
export interface Player {
  layout(): LayoutSize;
  /** False where a bigger wall would be too small to see (a very narrow screen). */
  grows(): boolean;
  /**
   * Shows this many computers, one after the other. Answers how long it takes
   * until the last one has come or gone, in milliseconds.
   */
  resize(layout: LayoutSize): number;
  /** Where the pointer is now. */
  at(): { id: ComputerId; fx: number; fy: number };
  /** Moves the pointer on the screen it is on, or onto a neighbor's. */
  move(id: ComputerId, fx: number, fy: number, ms: number): void;
  /** Types text on the computer the pointer is on. */
  write(text: string): void;
  /** The middle of a button drawn on a screen. */
  spot(id: ComputerId, act: Act): [number, number];
  /** Presses the button the pointer is on. */
  click(act: Act): void;
  /** Puts notes and clipboard back as they were before the example. */
  reset(): void;
}

export type Step =
  | { go: ComputerId; to?: Act }
  | { write: true }
  | { click: Act }
  | { rest: number }
  | { layout: LayoutSize }
  | { reset: true };

const go = (id: ComputerId, to?: Act): Step => ({ go: id, to });

// Every `go` names a neighbor of the computer before it. Only the first one
// of a round may be further away, when the visitor left the pointer elsewhere.
const ACT_1: Step[] = [
  go('host'),
  { rest: 700 },
  go('r'),
  { write: true },
  { rest: 500 },
  go('host', 'copy'),
  { click: 'copy' },
  go('l', 'paste'),
  { click: 'paste' },
  { rest: 500 },
  go('host'),
];
const ACT_2: Step[] = [go('d', 'paste'), { click: 'paste' }, { rest: 400 }, go('host')];
const ACT_3: Step[] = [go('r'), go('ur'), { rest: 800 }, go('r'), go('host')];

/**
 * Unhurried: a breath before the wall grows, time to look at it after it has
 * grown, and a while with all nine before they go.
 */
const BREATH = 600;
const LOOK = 1100;
const STAY = 4000;

/**
 * One round of the example. With `grows` it starts from three computers and
 * adds the others; without, it stays with the `layout` it finds and plays the
 * acts that fit in it. A `small` round is act 1 alone: it still returns to
 * three computers where it may change the number, and never adds any.
 */
export function script(layout: LayoutSize, grows: boolean, small = false): Step[] {
  if (small) {
    const back: Step[] = grows ? [{ layout: 3 }] : [];
    return [{ reset: true }, ...back, ...ACT_1, { rest: STAY }];
  }
  if (!grows) {
    return [
      { reset: true },
      ...ACT_1,
      ...(layout >= 5 ? ACT_2 : []),
      ...(layout === 9 ? ACT_3 : []),
      { rest: STAY },
    ];
  }
  return [
    { reset: true },
    { layout: 3 },
    ...ACT_1,
    { rest: BREATH },
    { layout: 5 },
    { rest: LOOK },
    ...ACT_2,
    { rest: BREATH },
    { layout: 9 },
    { rest: LOOK },
    ...ACT_3,
    { rest: STAY },
    { layout: 3 },
    { reset: true },
    { rest: 1500 },
  ];
}

/** One glide of the pointer, and the time between two letters. */
const GLIDE = 420;
const KEY = 95;

export interface Autoplay {
  readonly running: boolean;
  start(): void;
  /** Stops at once and puts the notes back. The wall keeps the size it has. */
  stop(): void;
}

/** `small` keeps the example to three computers (a slow computer). */
export function createAutoplay(player: Player, text: string, small = false): Autoplay {
  let timer = 0;
  let running = false;
  let steps: Step[] = [];
  let index = 0;

  const later = (ms: number, then: () => void) => {
    timer = window.setTimeout(then, ms);
  };

  function next(): void {
    if (!running) return;
    if (index >= steps.length) {
      steps = script(player.layout(), player.grows(), small);
      index = 0;
    }
    const step = steps[index];
    index += 1;

    if ('reset' in step) {
      player.reset();
      next();
    } else if ('layout' in step) {
      // The window may have become too narrow since the round began.
      if (step.layout === player.layout() || !player.grows()) next();
      else later(player.resize(step.layout), next);
    } else if ('rest' in step) {
      later(step.rest, next);
    } else if ('click' in step) {
      later(250, () => {
        player.click(step.click);
        later(450, next);
      });
    } else if ('write' in step) {
      const letters = Array.from(text);
      const key = (i: number) => {
        if (i >= letters.length) return next();
        player.write(letters[i]);
        later(KEY, () => key(i + 1));
      };
      later(300, () => key(0));
    } else {
      travel(step.go, step.to);
    }
  }

  /**
   * To a place on `id`, one shared edge at a time: first to the edge, at the
   * height the pointer will arrive at, then across it.
   */
  function travel(id: ComputerId, to?: Act): void {
    const from = player.at();
    const layout = player.layout();
    // A button has its own place. Otherwise the pointer rests beside the
    // note's window, where it covers neither the words nor a button.
    const [fx, fy] = to ? player.spot(id, to) : [0.7, 0.68];
    if (from.id === id) {
      player.move(id, fx, fy, GLIDE);
      return later(GLIDE, next);
    }
    const hop = route(layout, from.id, id)[1];
    const side = DIRECTIONS.find((d) => neighbor(layout, from.id, d.name) === hop);
    if (!hop || !side) {
      // The computer is not on the wall (a round written for a bigger one):
      // leave the step out.
      return next();
    }
    // On the way through a computer in between, aim for its middle.
    const [tx, ty] = hop === id ? [fx, fy] : [0.5, 0.5];
    const edge = (step: number, target: number) => (step > 0 ? 1 : step < 0 ? 0 : target);
    player.move(from.id, edge(side.col, tx), edge(side.row, ty), GLIDE);
    later(GLIDE, () => {
      player.move(hop, tx, ty, GLIDE);
      later(GLIDE + 150, () => (hop === id ? next() : travel(id, to)));
    });
  }

  return {
    get running() {
      return running;
    },
    start() {
      if (running) return;
      running = true;
      steps = [];
      index = 0;
      next();
    },
    stop() {
      if (!running) return;
      running = false;
      window.clearTimeout(timer);
      player.reset();
    },
  };
}
