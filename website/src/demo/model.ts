// The rules of the demo wall on the home page: which computers a layout shows,
// which of them share an edge, where the pointer is for a position of the
// visitor's mouse or finger, the way from one computer to another, and what
// typing, copying and pasting do.
//
// Everything here is a pure function. Nothing touches the page, so the rules
// are tested with plain `node` (tests/demo-model.test.mjs). For that reason
// this file uses only erasable TypeScript (no enums, no namespaces, no
// parameter properties) and imports with the ".ts" extension.
//
// Positions, the order of the computers and their names come from
// src/data/demo.ts and are not repeated here.

import { COMPUTERS, DEFAULT_LAYOUT, HOST } from '../data/demo.ts';
import type { Computer, ComputerId, LayoutSize } from '../data/demo.ts';

export type Direction = 'right' | 'left' | 'down' | 'up';

/** The four sides of a screen, with the step each one takes on the grid. */
export const DIRECTIONS: readonly { name: Direction; col: number; row: number }[] = [
  { name: 'right', col: 1, row: 0 },
  { name: 'left', col: -1, row: 0 },
  { name: 'down', col: 0, row: 1 },
  { name: 'up', col: 0, row: -1 },
];

/** What the page shows in `data-demo-state`. */
export type DemoMode = 'static' | 'idle' | 'auto' | 'live' | 'paused';

/** A place on one computer's screen; `fx` and `fy` run from 0 to 1. */
export interface Position {
  id: ComputerId;
  fx: number;
  fy: number;
}

/** The cells a layout is drawn on. */
export interface Grid {
  cols: number;
  rows: number;
  /** Column and row (as in data/demo.ts) of the top left cell. */
  minCol: number;
  minRow: number;
}

/** Where the pointer goes for a position of the visitor. */
export interface Move extends Position {
  /**
   * The computers the pointer passes, the one it starts on and the one it
   * ends on included. Each step crosses an edge two computers share.
   */
  path: ComputerId[];
  /** True when the visitor is on no computer: the pointer waits at the edge. */
  blocked: boolean;
}

export interface DemoState {
  layout: LayoutSize;
  /** The computer the pointer is on. */
  active: ComputerId;
  fx: number;
  fy: number;
  /** One line of text per computer; a computer without an entry has none. */
  notes: Partial<Record<ComputerId, string>>;
  /** The demo's own clipboard. Never the visitor's. */
  clipboard: string;
  mode: DemoMode;
}

/** The longest a note gets, in characters as a reader counts them. */
export const NOTE_LIMIT = 40;

// ------------------------------------------------------------------ layouts

const BY_ID = new Map<ComputerId, Computer>(COMPUTERS.map((c) => [c.id, c]));
const IN_ORDER: readonly Computer[] = [...COMPUTERS].sort((a, b) => a.order - b.order);

/** The computers of a layout, in the order in which they appear. */
export function members(layout: LayoutSize): Computer[] {
  return IN_ORDER.filter((c) => c.order < layout);
}

function member(layout: LayoutSize, id: ComputerId): Computer | null {
  const computer = BY_ID.get(id);
  return computer && computer.order < layout ? computer : null;
}

function at(layout: LayoutSize, col: number, row: number): Computer | null {
  return IN_ORDER.find((c) => c.order < layout && c.col === col && c.row === row) ?? null;
}

/** The cells of a layout: the box around its computers, cut into equal cells. */
export function grid(layout: LayoutSize): Grid {
  const list = members(layout);
  const cols = list.map((c) => c.col);
  const rows = list.map((c) => c.row);
  const minCol = Math.min(...cols);
  const minRow = Math.min(...rows);
  return {
    cols: Math.max(...cols) - minCol + 1,
    rows: Math.max(...rows) - minRow + 1,
    minCol,
    minRow,
  };
}

/**
 * The computer that shares the edge on this side, or null when there is none.
 * Computers that only touch at a corner are not neighbors.
 */
export function neighbor(layout: LayoutSize, id: ComputerId, direction: Direction): ComputerId | null {
  const from = member(layout, id);
  const step = DIRECTIONS.find((d) => d.name === direction);
  if (!from || !step) return null;
  return at(layout, from.col + step.col, from.row + step.row)?.id ?? null;
}

// ---------------------------------------------------------------- positions

const clamp01 = (value: number): number => Math.min(1, Math.max(0, value));

/**
 * The computer under a position on the stage, and the place inside its cell.
 * `x` and `y` run from 0 to 1 across the grid of the layout. The place inside
 * the cell is the place on that computer's screen, which is why the pointer
 * enters a neighbor at the height it left the other one. Null for an empty
 * cell and for a position outside the stage.
 */
export function locate(layout: LayoutSize, x: number, y: number): Position | null {
  if (!(x >= 0 && x <= 1 && y >= 0 && y <= 1)) return null;
  const g = grid(layout);
  const col = Math.min(g.cols - 1, Math.floor(x * g.cols));
  const row = Math.min(g.rows - 1, Math.floor(y * g.rows));
  const computer = at(layout, g.minCol + col, g.minRow + row);
  if (!computer) return null;
  return { id: computer.id, fx: x * g.cols - col, fy: y * g.rows - row };
}

/**
 * The way from one computer to another that crosses only shared edges and is
 * as short as possible; both ends are included. Where two ways are equally
 * short, the one whose next computer comes first in the order of data/demo.ts
 * wins. Empty when one of the two is not part of the layout.
 */
export function route(layout: LayoutSize, from: ComputerId, to: ComputerId): ComputerId[] {
  if (!member(layout, from) || !member(layout, to)) return [];

  // Steps to the destination from every computer, found from the far end.
  const steps = new Map<ComputerId, number>([[to, 0]]);
  const queue: ComputerId[] = [to];
  for (let i = 0; i < queue.length; i += 1) {
    const here = queue[i];
    for (const { name } of DIRECTIONS) {
      const next = neighbor(layout, here, name);
      if (next === null || steps.has(next)) continue;
      steps.set(next, steps.get(here)! + 1);
      queue.push(next);
    }
  }

  const left = steps.get(from);
  if (left === undefined) return [];
  const path: ComputerId[] = [from];
  let here = from;
  for (let remaining = left; remaining > 0; remaining -= 1) {
    let best: Computer | null = null;
    for (const { name } of DIRECTIONS) {
      const id = neighbor(layout, here, name);
      if (id === null || steps.get(id) !== remaining - 1) continue;
      const candidate = BY_ID.get(id)!;
      if (!best || candidate.order < best.order) best = candidate;
    }
    if (!best) return [];
    here = best.id;
    path.push(here);
  }
  return path;
}

/**
 * Where the pointer waits on its computer while the visitor is somewhere it
 * cannot follow (an empty cell, or outside the stage): on the edge that faces
 * the visitor. Null when the computer is not part of the layout.
 */
export function clampToward(layout: LayoutSize, active: ComputerId, x: number, y: number): Position | null {
  const computer = member(layout, active);
  if (!computer) return null;
  const g = grid(layout);
  const fx = x * g.cols - (computer.col - g.minCol);
  const fy = y * g.rows - (computer.row - g.minRow);
  return {
    id: active,
    fx: Number.isFinite(fx) ? clamp01(fx) : 0.5,
    fy: Number.isFinite(fy) ? clamp01(fy) : 0.5,
  };
}

/**
 * The pointer for a position of the visitor, starting from the computer it is
 * on. On a computer: the pointer goes there, through the computers in between
 * when the two share no edge. Anywhere else: it stays and waits at the edge.
 */
export function moveTo(layout: LayoutSize, active: ComputerId, x: number, y: number): Move | null {
  const hit = locate(layout, x, y);
  if (hit) {
    const path = route(layout, active, hit.id);
    if (path.length) return { ...hit, path, blocked: false };
  }
  const held = clampToward(layout, active, x, y);
  return held ? { ...held, path: [active], blocked: true } : null;
}

// -------------------------------------------------------------------- state

/** The demo as it starts: three computers, the pointer in the middle of the host. */
export function initialState(sample = ''): DemoState {
  const notes: DemoState['notes'] = {};
  if (sample) notes[HOST] = trim(sample);
  return { layout: DEFAULT_LAYOUT, active: HOST, fx: 0.5, fy: 0.5, notes, clipboard: '', mode: 'static' };
}

/**
 * Another layout. A pointer on a computer the new layout does not show goes
 * back to the middle of the host. The notes are kept.
 */
export function setLayout(state: DemoState, layout: LayoutSize): DemoState {
  if (state.layout === layout) return state;
  if (member(layout, state.active)) return { ...state, layout };
  return { ...state, layout, active: HOST, fx: 0.5, fy: 0.5 };
}

// ------------------------------------------------------- notes and clipboard

type Segmenter = { segment(text: string): Iterable<{ segment: string }> };
const segmenter: Segmenter | null =
  typeof Intl !== 'undefined' && 'Segmenter' in Intl
    ? new Intl.Segmenter(undefined, { granularity: 'grapheme' })
    : null;

/** The characters of a text as a reader counts them (an emoji is one). */
function characters(text: string): string[] {
  if (segmenter) return Array.from(segmenter.segment(text), (part) => part.segment);
  return Array.from(text);
}

/** Keeps the end of a text that is longer than a note may be. */
function trim(text: string): string {
  const list = characters(text);
  return list.length > NOTE_LIMIT ? list.slice(-NOTE_LIMIT).join('') : text;
}

/** The note of the computer the pointer is on. */
export function note(state: DemoState, id: ComputerId = state.active): string {
  return state.notes[id] ?? '';
}

function withNote(state: DemoState, text: string): DemoState {
  const notes: DemoState['notes'] = { ...state.notes };
  notes[state.active] = text;
  return { ...state, notes };
}

/**
 * Adds what the visitor typed to the note of the computer the pointer is on.
 * Control characters (line breaks, tabs) are left out. A note longer than
 * NOTE_LIMIT loses its beginning.
 */
export function type(state: DemoState, text: string): DemoState {
  const visible = text.replace(/\p{Cc}/gu, '');
  if (!visible) return state;
  return withNote(state, trim(note(state) + visible));
}

/** Removes the last character of the note. */
export function backspace(state: DemoState): DemoState {
  const list = characters(note(state));
  if (list.length === 0) return state;
  return withNote(state, list.slice(0, -1).join(''));
}

/** Copying needs a note that is not empty. */
export function canCopy(state: DemoState): boolean {
  return note(state) !== '';
}

/** Pasting needs something on the demo's clipboard. */
export function canPaste(state: DemoState): boolean {
  return state.clipboard !== '';
}

/** Puts the note of the computer the pointer is on onto the demo's clipboard. */
export function copy(state: DemoState): DemoState {
  return canCopy(state) ? { ...state, clipboard: note(state) } : state;
}

/** Adds the demo's clipboard to the note of the computer the pointer is on. */
export function paste(state: DemoState): DemoState {
  return canPaste(state) ? withNote(state, trim(note(state) + state.clipboard)) : state;
}
