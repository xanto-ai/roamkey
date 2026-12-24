// Unit tests for the rules of the demo wall (src/demo/model.ts) and its data
// (src/data/demo.ts). Run from the repository root:
//
//   pnpm --dir website test
//   pnpm --dir website exec node --test tests/demo-model.test.mjs
//
// Node 22.18 or later runs the TypeScript sources as they are. The expected
// values below are written out by hand from the demo contract; they are not
// derived from the code under test.

import assert from 'node:assert/strict';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { COMPUTERS, DEFAULT_LAYOUT, HOST, LAYOUTS, wallpaperUrl } from '../src/data/demo.ts';
import {
  DIRECTIONS,
  NOTE_LIMIT,
  backspace,
  canCopy,
  canPaste,
  clampToward,
  copy,
  grid,
  initialState,
  locate,
  members,
  moveTo,
  neighbor,
  note,
  paste,
  route,
  setLayout,
  type,
} from '../src/demo/model.ts';

const here = dirname(fileURLToPath(import.meta.url));
const wallpapers = resolve(here, '..', '..', 'docs', 'tour', 'wallpapers');

// ------------------------------------------------------------- the contract

// order, id, col, row, name, wallpaper
const TABLE = [
  [0, 'host', 0, 0, 'Studio Mac', 'studio'],
  [1, 'r', 1, 0, 'Office PC', 'office'],
  [2, 'l', -1, 0, 'MacBook', 'macbook'],
  [3, 'd', 0, 1, 'Build Box', 'forest'],
  [4, 'u', 0, -1, 'Lab PC', 'harbor'],
  [5, 'dr', 1, 1, 'Render Mac', 'dunes'],
  [6, 'ur', 1, -1, 'Mix Desk', 'night'],
  [7, 'dl', -1, 1, 'Test Bench', 'meadow'],
  [8, 'ul', -1, -1, 'Front Desk', 'dawn'],
];

const MEMBERS = {
  3: ['host', 'r', 'l'],
  5: ['host', 'r', 'l', 'd', 'u'],
  9: ['host', 'r', 'l', 'd', 'u', 'dr', 'ur', 'dl', 'ul'],
};

// Every edge two computers share, written once as [a, direction, b]: going in
// `direction` from `a` leads to `b`. The opposite direction leads back.
const EDGES = {
  3: [
    ['l', 'right', 'host'],
    ['host', 'right', 'r'],
  ],
  5: [
    ['l', 'right', 'host'],
    ['host', 'right', 'r'],
    ['u', 'down', 'host'],
    ['host', 'down', 'd'],
  ],
  9: [
    ['ul', 'right', 'u'],
    ['u', 'right', 'ur'],
    ['l', 'right', 'host'],
    ['host', 'right', 'r'],
    ['dl', 'right', 'd'],
    ['d', 'right', 'dr'],
    ['ul', 'down', 'l'],
    ['l', 'down', 'dl'],
    ['u', 'down', 'host'],
    ['host', 'down', 'd'],
    ['ur', 'down', 'r'],
    ['r', 'down', 'dr'],
  ],
};

const OPPOSITE = { right: 'left', left: 'right', down: 'up', up: 'down' };
const STEP = { right: [1, 0], left: [-1, 0], down: [0, 1], up: [0, -1] };
const ALL_DIRECTIONS = ['right', 'left', 'down', 'up'];
const CELL = Object.fromEntries(TABLE.map(([, id, col, row]) => [id, [col, row]]));

/** Both directions of every shared edge: "a>direction" → b. */
function crossings(layout) {
  const out = new Map();
  for (const [a, direction, b] of EDGES[layout]) {
    out.set(`${a}>${direction}`, b);
    out.set(`${b}>${OPPOSITE[direction]}`, a);
  }
  return out;
}

/**
 * A position on the stage: the place (fx, fy) in the cell that is `[dc, dr]`
 * cells away from the cell of `id`. Layout 3 is one row of three cells, the
 * other two are three rows of three.
 */
function stagePoint(layout, id, fx, fy, [dc, dr] = [0, 0]) {
  const [col, row] = CELL[id];
  const x = (col + dc + 1 + fx) / 3;
  const y = layout === 3 ? row + dr + fy : (row + dr + 1 + fy) / 3;
  return [x, y];
}

const near = (actual, expected, message) =>
  assert.ok(Math.abs(actual - expected) < 1e-9, `${message ?? 'value'}: ${actual} is not ${expected}`);

// --------------------------------------------------------------------- data

test('data: nine computers with the positions, order, names and wallpapers of the contract', () => {
  assert.equal(COMPUTERS.length, 9);
  for (const [order, id, col, row, name, wallpaper] of TABLE) {
    const computer = COMPUTERS.find((c) => c.id === id);
    assert.ok(computer, `computer "${id}" exists`);
    assert.deepEqual(
      [computer.order, computer.col, computer.row, computer.name, computer.wallpaper],
      [order, col, row, name, wallpaper],
      `computer "${id}"`,
    );
    assert.ok(['mac', 'pc', 'linux'].includes(computer.kind), `kind of "${id}"`);
    assert.equal(wallpaperUrl(computer), `/media/wallpapers/${wallpaper}.svg`);
  }
  assert.equal(HOST, 'host');
  assert.deepEqual([...LAYOUTS], [3, 5, 9]);
  assert.equal(DEFAULT_LAYOUT, 3);
  assert.equal(new Set(COMPUTERS.map((c) => c.wallpaper)).size, 9, 'every computer has its own wallpaper');
  assert.equal(new Set(COMPUTERS.map((c) => c.name)).size, 9, 'every computer has its own name');
});

test('data: every wallpaper is a small drawing of our own in docs/tour/wallpapers', () => {
  for (const { wallpaper } of COMPUTERS) {
    const file = join(wallpapers, `${wallpaper}.svg`);
    assert.ok(existsSync(file), `${wallpaper}.svg exists`);
    assert.ok(statSync(file).size <= 3000, `${wallpaper}.svg is at most 3 kB`);
    const svg = readFileSync(file, 'utf8');
    assert.match(svg, /^<svg xmlns="http:\/\/www\.w3\.org\/2000\/svg" viewBox="0 0 640 400"/, `${wallpaper}.svg header`);
    // No text, no bitmaps, nothing loaded from elsewhere, no script.
    assert.doesNotMatch(svg, /<(text|tspan|image|foreignObject|script|style|use)\b/i, `${wallpaper}.svg elements`);
    assert.doesNotMatch(svg, /\b(href|src)\s*=|url\(\s*['"]?(?!#)|data:|@import/i, `${wallpaper}.svg references`);
    const withoutNamespace = svg.replace('xmlns="http://www.w3.org/2000/svg"', '');
    assert.doesNotMatch(withoutNamespace, /https?:|\/\//i, `${wallpaper}.svg addresses`);
  }
});

// ------------------------------------------------------------------ layouts

test('members: each layout shows its computers in the order they appear', () => {
  for (const layout of [3, 5, 9]) {
    assert.deepEqual(
      members(layout).map((c) => c.id),
      MEMBERS[layout],
      `layout ${layout}`,
    );
  }
});

test('members: after the host come right, left, below, above, then the four corners', () => {
  const places = members(9).map((c) => [c.col, c.row]);
  assert.deepEqual(places, [
    [0, 0], // host
    [1, 0], // right
    [-1, 0], // left
    [0, 1], // below
    [0, -1], // above
    [1, 1], // below right
    [1, -1], // above right
    [-1, 1], // below left
    [-1, -1], // above left
  ]);
});

test('grid: three cells in a row for 3 computers, three by three for 5 and 9', () => {
  assert.deepEqual(grid(3), { cols: 3, rows: 1, minCol: -1, minRow: 0 });
  assert.deepEqual(grid(5), { cols: 3, rows: 3, minCol: -1, minRow: -1 });
  assert.deepEqual(grid(9), { cols: 3, rows: 3, minCol: -1, minRow: -1 });
});

// ---------------------------------------------------------------- neighbors

test('the edge lists of this test have 2, 4 and 12 shared edges', () => {
  assert.equal(EDGES[3].length, 2);
  assert.equal(EDGES[5].length, 4);
  assert.equal(EDGES[9].length, 12);
  assert.equal(crossings(3).size, 4);
  assert.equal(crossings(5).size, 8);
  assert.equal(crossings(9).size, 24);
});

for (const layout of [3, 5, 9]) {
  const expected = crossings(layout);

  test(`neighbor, ${layout} computers: every shared edge is crossed both ways, every other side is closed`, () => {
    let open = 0;
    let closed = 0;
    for (const id of MEMBERS[layout]) {
      for (const direction of ALL_DIRECTIONS) {
        const want = expected.get(`${id}>${direction}`) ?? null;
        assert.equal(neighbor(layout, id, direction), want, `${id} going ${direction}`);
        if (want === null) closed += 1;
        else open += 1;
      }
    }
    assert.equal(open, expected.size);
    assert.equal(open + closed, MEMBERS[layout].length * 4);
  });

  test(`pointer, ${layout} computers: it crosses every shared edge both ways and enters at the place it left`, () => {
    for (const [key, to] of expected) {
      const [from, direction] = key.split('>');
      const [dc, dr] = STEP[direction];
      // 30 % along the shared edge, just past it on the other computer.
      const along = 0.3;
      const depth = 0.02;
      const fx = dc === 1 ? depth : dc === -1 ? 1 - depth : along;
      const fy = dr === 1 ? depth : dr === -1 ? 1 - depth : along;
      const [x, y] = stagePoint(layout, from, fx, fy, [dc, dr]);

      const move = moveTo(layout, from, x, y);
      assert.equal(move.id, to, `${from} going ${direction}`);
      assert.deepEqual(move.path, [from, to], `${from} going ${direction}: path`);
      assert.equal(move.blocked, false);
      near(move.fx, fx, `${from} going ${direction}: fx`);
      near(move.fy, fy, `${from} going ${direction}: fy`);

      // Just before the edge, on the computer it leaves, the place along the
      // edge is the same.
      const [x0, y0] = stagePoint(layout, from, dc === 1 ? 1 - depth : dc === -1 ? depth : along, dr === 1 ? 1 - depth : dr === -1 ? depth : along);
      const before = locate(layout, x0, y0);
      assert.equal(before.id, from);
      if (dc !== 0) near(before.fy, move.fy, `${from} going ${direction}: same height on both sides`);
      else near(before.fx, move.fx, `${from} going ${direction}: same place on both sides`);
    }
  });

  test(`pointer, ${layout} computers: a side without a neighbor holds it at that edge`, () => {
    let held = 0;
    for (const id of MEMBERS[layout]) {
      for (const direction of ALL_DIRECTIONS) {
        if (expected.has(`${id}>${direction}`)) continue;
        const [dc, dr] = STEP[direction];
        const [x, y] = stagePoint(layout, id, 0.5, 0.3, [dc, dr]);
        assert.equal(locate(layout, x, y), null, `${id} going ${direction}: nothing there`);

        const move = moveTo(layout, id, x, y);
        assert.equal(move.id, id, `${id} going ${direction}: stays`);
        assert.deepEqual(move.path, [id]);
        assert.equal(move.blocked, true);
        if (direction === 'right') near(move.fx, 1);
        if (direction === 'left') near(move.fx, 0);
        if (direction === 'down') near(move.fy, 1);
        if (direction === 'up') near(move.fy, 0);
        held += 1;
      }
    }
    assert.equal(held, MEMBERS[layout].length * 4 - expected.size);
  });
}

test('neighbor: a computer that is not in the layout has no neighbors and is nobody\'s neighbor', () => {
  for (const direction of ALL_DIRECTIONS) {
    assert.equal(neighbor(3, 'd', direction), null);
    assert.equal(neighbor(5, 'dr', direction), null);
  }
  assert.equal(neighbor(3, 'host', 'down'), null);
  assert.equal(neighbor(5, 'r', 'down'), null);
  assert.equal(neighbor(9, 'host', 'sideways'), null);
});

test('neighbor: the directions are right, left, down, up', () => {
  assert.deepEqual(DIRECTIONS.map((d) => d.name), ALL_DIRECTIONS);
  for (const { name, col, row } of DIRECTIONS) assert.deepEqual([col, row], STEP[name]);
});

// ---------------------------------------------------------------- positions

test('locate: the place in the cell is the place on that screen', () => {
  // Three in a row: the stage is three cells wide and one cell high.
  let at = locate(3, 0.5, 0.5);
  assert.equal(at.id, 'host');
  near(at.fx, 0.5);
  near(at.fy, 0.5);

  at = locate(3, 0.1, 0.8);
  assert.equal(at.id, 'l');
  near(at.fx, 0.3);
  near(at.fy, 0.8);

  at = locate(3, 0.9, 0.25);
  assert.equal(at.id, 'r');
  near(at.fx, 0.7);
  near(at.fy, 0.25);

  // Three by three: a third of the stage is one screen.
  at = locate(9, 0.9, 0.1);
  assert.equal(at.id, 'ur');
  near(at.fx, 0.7);
  near(at.fy, 0.3);

  at = locate(9, 0.2, 0.9);
  assert.equal(at.id, 'dl');
  near(at.fx, 0.6);
  near(at.fy, 0.7);

  at = locate(5, 0.5, 0.95);
  assert.equal(at.id, 'd');
  near(at.fx, 0.5);
  near(at.fy, 0.85);
});

test('locate: crossing a shared edge keeps the height (or the place along a horizontal edge)', () => {
  // Host to the right, 3 computers, 30 % down the screen.
  const left = locate(3, 2 / 3 - 0.001, 0.3);
  const right = locate(3, 2 / 3 + 0.001, 0.3);
  assert.equal(left.id, 'host');
  assert.equal(right.id, 'r');
  near(left.fy, 0.3);
  near(right.fy, 0.3);
  assert.ok(left.fx > 0.99 && right.fx < 0.01);

  // Host upwards, 9 computers, 80 % across the screen.
  const x = (1 + 0.8) / 3;
  const below = locate(9, x, 1 / 3 + 0.001);
  const above = locate(9, x, 1 / 3 - 0.001);
  assert.equal(below.id, 'host');
  assert.equal(above.id, 'u');
  near(below.fx, 0.8);
  near(above.fx, 0.8);
  assert.ok(below.fy < 0.01 && above.fy > 0.99);
});

test('locate: every computer is found at the middle of its own cell, in every layout', () => {
  for (const layout of [3, 5, 9]) {
    for (const id of MEMBERS[layout]) {
      const at = locate(layout, ...stagePoint(layout, id, 0.5, 0.5));
      assert.equal(at.id, id, `layout ${layout}, ${id}`);
      near(at.fx, 0.5);
      near(at.fy, 0.5);
    }
  }
});

test('locate: the rim of the stage still belongs to the outer computers', () => {
  assert.deepEqual(locate(3, 0, 0), { id: 'l', fx: 0, fy: 0 });
  assert.deepEqual(locate(3, 1, 1), { id: 'r', fx: 1, fy: 1 });
  assert.deepEqual(locate(9, 0, 0), { id: 'ul', fx: 0, fy: 0 });
  assert.deepEqual(locate(9, 1, 1), { id: 'dr', fx: 1, fy: 1 });
});

test('locate: empty cells give nothing', () => {
  // The four corners of the cross are empty.
  for (const [x, y] of [[0.1, 0.1], [0.9, 0.1], [0.1, 0.9], [0.9, 0.9]]) {
    assert.equal(locate(5, x, y), null, `layout 5 at ${x}, ${y}`);
    assert.notEqual(locate(9, x, y), null, `layout 9 at ${x}, ${y}`);
  }
});

test('locate: outside the stage gives nothing', () => {
  for (const layout of [3, 5, 9]) {
    for (const [x, y] of [[-0.01, 0.5], [1.01, 0.5], [0.5, -0.01], [0.5, 1.01], [-3, -3], [NaN, 0.5], [0.5, NaN], [Infinity, 0.5]]) {
      assert.equal(locate(layout, x, y), null, `layout ${layout} at ${x}, ${y}`);
    }
  }
});

test('clampToward: the pointer waits on the edge that faces the visitor', () => {
  // Past the right edge of the rightmost computer, 30 % down.
  let held = clampToward(3, 'r', 1.2, 0.3);
  assert.equal(held.id, 'r');
  near(held.fx, 1);
  near(held.fy, 0.3);

  // Left of the stage and above it: the top left corner of the screen.
  held = clampToward(3, 'l', -0.4, -2);
  near(held.fx, 0);
  near(held.fy, 0);

  // Below a row of three, under the middle of the host.
  held = clampToward(3, 'host', 0.5, 1.7);
  near(held.fx, 0.5);
  near(held.fy, 1);

  // The cross: the visitor is in the empty top right cell, the pointer on the host.
  held = clampToward(5, 'host', 0.9, 0.1);
  assert.equal(held.id, 'host');
  near(held.fx, 1);
  near(held.fy, 0);

  // The cross: on the right computer, the visitor straight above it.
  held = clampToward(5, 'r', (2 + 0.25) / 3, 0.2);
  near(held.fx, 0.25);
  near(held.fy, 0);

  // A position inside the computer's own cell is left alone.
  held = clampToward(9, 'dl', ...stagePoint(9, 'dl', 0.2, 0.6));
  near(held.fx, 0.2);
  near(held.fy, 0.6);
});

test('clampToward: nothing for a computer outside the layout, the middle for a position that is no number', () => {
  assert.equal(clampToward(3, 'u', 0.5, 0.5), null);
  assert.deepEqual(clampToward(3, 'host', NaN, NaN), { id: 'host', fx: 0.5, fy: 0.5 });
});

// ------------------------------------------------------------------- routes

test('route: in the cross, from the computer above to the one on the right through the host', () => {
  assert.deepEqual(route(5, 'u', 'r'), ['u', 'host', 'r']);
  assert.deepEqual(route(5, 'r', 'u'), ['r', 'host', 'u']);
  assert.deepEqual(route(5, 'l', 'r'), ['l', 'host', 'r']);
  assert.deepEqual(route(5, 'd', 'l'), ['d', 'host', 'l']);
  assert.deepEqual(route(3, 'l', 'r'), ['l', 'host', 'r']);
});

test('route: the ends are included, neighbors are one step apart, a computer is zero steps from itself', () => {
  assert.deepEqual(route(9, 'host', 'host'), ['host']);
  assert.deepEqual(route(9, 'host', 'u'), ['host', 'u']);
  assert.deepEqual(route(9, 'ul', 'u'), ['ul', 'u']);
});

test('route: corners are reached around the corner, never across it', () => {
  assert.equal(route(9, 'host', 'dr').length, 3);
  assert.equal(route(9, 'ul', 'dr').length, 5);
  assert.equal(route(9, 'ur', 'dl').length, 5);
});

test('route: of two equally short ways, the one through the earlier computer wins', () => {
  // r (order 1) before d (order 3).
  assert.deepEqual(route(9, 'host', 'dr'), ['host', 'r', 'dr']);
  // l (order 2) before u (order 4).
  assert.deepEqual(route(9, 'ul', 'host'), ['ul', 'l', 'host']);
  // r (1) before u (4).
  assert.deepEqual(route(9, 'host', 'ur'), ['host', 'r', 'ur']);
  // host (0) before ur (6).
  assert.deepEqual(route(9, 'u', 'r'), ['u', 'host', 'r']);
  // host (0) before dl (7), then r (1) before d (3).
  assert.deepEqual(route(9, 'l', 'dr'), ['l', 'host', 'r', 'dr']);
  // l (2) before u (4), host (0) before dl (7), r (1) before d (3).
  assert.deepEqual(route(9, 'ul', 'dr'), ['ul', 'l', 'host', 'r', 'dr']);
  // r (1) before u (4), host (0) before dr (5), l (2) before d (3).
  assert.deepEqual(route(9, 'ur', 'dl'), ['ur', 'r', 'host', 'l', 'dl']);
});

test('route: between any two computers, every step crosses a shared edge and none is wasted', () => {
  for (const layout of [3, 5, 9]) {
    const expected = crossings(layout);
    const shared = new Set([...expected].map(([key, to]) => `${key.split('>')[0]}-${to}`));
    for (const from of MEMBERS[layout]) {
      for (const to of MEMBERS[layout]) {
        const path = route(layout, from, to);
        const where = `layout ${layout}, ${from} to ${to}`;
        assert.equal(path[0], from, where);
        assert.equal(path.at(-1), to, where);
        assert.equal(new Set(path).size, path.length, `${where}: no computer twice`);
        for (let i = 1; i < path.length; i += 1) {
          assert.ok(shared.has(`${path[i - 1]}-${path[i]}`), `${where}: ${path[i - 1]} and ${path[i]} share an edge`);
        }
        // The shortest way is as long as the distance on the grid. That holds
        // in the cross too: two arms are two cells apart, through the host.
        const [c0, r0] = CELL[from];
        const [c1, r1] = CELL[to];
        const steps = Math.abs(c0 - c1) + Math.abs(r0 - r1);
        assert.equal(path.length, steps + 1, `${where}: length`);
      }
    }
  }
});

test('route: nothing when one end is not in the layout', () => {
  assert.deepEqual(route(3, 'host', 'd'), []);
  assert.deepEqual(route(3, 'u', 'host'), []);
  assert.deepEqual(route(5, 'host', 'dr'), []);
});

test('moveTo: a computer that shares no edge is reached through the ones in between', () => {
  // The cross: the pointer is above, the visitor went around the empty corner to the right.
  let move = moveTo(5, 'u', ...stagePoint(5, 'r', 0.4, 0.6));
  assert.equal(move.id, 'r');
  assert.deepEqual(move.path, ['u', 'host', 'r']);
  assert.equal(move.blocked, false);
  near(move.fx, 0.4);
  near(move.fy, 0.6);

  // A fast move across two screens.
  move = moveTo(3, 'l', ...stagePoint(3, 'r', 0.5, 0.5));
  assert.deepEqual(move.path, ['l', 'host', 'r']);

  // Nine computers, from the host straight to a corner.
  move = moveTo(9, 'host', ...stagePoint(9, 'dr', 0.1, 0.1));
  assert.deepEqual(move.path, ['host', 'r', 'dr']);

  // Staying on the same computer is a path of one.
  move = moveTo(9, 'host', ...stagePoint(9, 'host', 0.9, 0.2));
  assert.deepEqual(move.path, ['host']);
  assert.equal(move.blocked, false);
});

test('moveTo: in the cross, an empty corner holds the pointer until the visitor reaches a computer', () => {
  // On the right computer, the visitor moves up into the empty corner…
  const corner = moveTo(5, 'r', ...stagePoint(5, 'r', 0.5, 0.8, [0, -1]));
  assert.equal(corner.id, 'r');
  assert.equal(corner.blocked, true);
  near(corner.fy, 0);
  near(corner.fx, 0.5);
  // …and on to the left, into the cell of the computer above.
  const above = moveTo(5, corner.id, ...stagePoint(5, 'u', 0.9, 0.8));
  assert.equal(above.id, 'u');
  assert.deepEqual(above.path, ['r', 'host', 'u']);
});

test('moveTo: nothing when the pointer is on a computer the layout does not show', () => {
  assert.equal(moveTo(3, 'ul', 0.5, 0.5), null);
});

// -------------------------------------------------------------------- state

test('initialState: three computers, the pointer in the middle of the host, the sample on the host only', () => {
  const state = initialState('Lunch at noon?');
  assert.deepEqual(state, {
    layout: 3,
    active: 'host',
    fx: 0.5,
    fy: 0.5,
    notes: { host: 'Lunch at noon?' },
    clipboard: '',
    mode: 'static',
  });
  for (const { id } of COMPUTERS) assert.equal(note(state, id), id === 'host' ? 'Lunch at noon?' : '');
  assert.deepEqual(initialState().notes, {});
});

test('setLayout: the pointer stays where it is when its computer is still there, and goes home when it is not', () => {
  const nine = { ...setLayout(initialState('hi'), 9), active: 'ul', fx: 0.2, fy: 0.9 };
  assert.equal(nine.layout, 9);

  const three = setLayout(nine, 3);
  assert.deepEqual([three.layout, three.active, three.fx, three.fy], [3, 'host', 0.5, 0.5]);
  assert.deepEqual(three.notes, nine.notes);

  const onRight = { ...nine, active: 'r', fx: 0.2, fy: 0.9 };
  const kept = setLayout(onRight, 5);
  assert.deepEqual([kept.layout, kept.active, kept.fx, kept.fy], [5, 'r', 0.2, 0.9]);

  assert.equal(setLayout(nine, 9), nine);
});

test('type: the text goes to the computer the pointer is on, and to no other', () => {
  const start = initialState('Lunch at noon?');
  const onRight = { ...start, active: 'r' };
  const typed = type(type(onRight, 'On my'), ' way!');
  assert.equal(note(typed), 'On my way!');
  assert.equal(note(typed, 'r'), 'On my way!');
  assert.equal(note(typed, 'host'), 'Lunch at noon?');
  assert.equal(note(typed, 'l'), '');
  // The state it started from is not changed.
  assert.equal(note(onRight), '');
  assert.deepEqual(start.notes, { host: 'Lunch at noon?' });
});

test('type: text from an input method arrives in one piece; line breaks and tabs are left out', () => {
  const state = { ...initialState(), active: 'l' };
  assert.equal(note(type(state, '好，马上来')), '好，马上来');
  assert.equal(note(type(state, 'a\nb\tc\r')), 'abc');
  assert.equal(type(state, ''), state);
  assert.equal(type(state, '\n'), state);
});

test(`type: a note holds ${NOTE_LIMIT} characters; the beginning goes first`, () => {
  assert.equal(NOTE_LIMIT, 40);
  const forty = 'abcdefghijklmnopqrstuvwxyz0123456789ABCD';
  assert.equal(forty.length, 40);

  let state = type(initialState(), forty);
  assert.equal(note(state), forty);

  state = type(state, 'E');
  assert.equal(note(state), `${forty.slice(1)}E`);
  assert.equal(note(state).length, 40);

  state = type(state, 'FGH');
  assert.equal(note(state), `${forty.slice(4)}EFGH`);

  // More than a whole note at once: only its end is kept.
  const long = 'x'.repeat(25) + forty;
  assert.equal(note(type(initialState(), long)), forty);

  // An emoji and a Chinese character count as one each.
  const mixed = type(initialState(), '好'.repeat(39) + '👍🏽');
  assert.equal(note(mixed), '好'.repeat(39) + '👍🏽');
  assert.equal(note(type(mixed, '!')), '好'.repeat(38) + '👍🏽!');
});

test('backspace: removes the last character, and nothing from an empty note', () => {
  let state = type(initialState(), 'abc');
  state = backspace(state);
  assert.equal(note(state), 'ab');
  state = backspace(backspace(state));
  assert.equal(note(state), '');
  assert.equal(backspace(state), state);

  // A whole emoji goes at once.
  assert.equal(note(backspace(type(initialState(), 'ok👍🏽'))), 'ok');

  // Only the computer the pointer is on.
  const both = { ...type(initialState(), 'host'), active: 'r' };
  const right = backspace(type(both, 'xy'));
  assert.equal(note(right, 'r'), 'x');
  assert.equal(note(right, 'host'), 'host');
});

test('copy: takes the note of the computer the pointer is on; not available for an empty note', () => {
  const start = initialState('Lunch at noon?');
  assert.equal(canCopy(start), true);
  const copied = copy(start);
  assert.equal(copied.clipboard, 'Lunch at noon?');
  assert.equal(note(copied), 'Lunch at noon?');

  const onEmpty = { ...copied, active: 'r' };
  assert.equal(canCopy(onEmpty), false);
  // Nothing happens, and what was copied before is still there.
  assert.equal(copy(onEmpty), onEmpty);
  assert.equal(copy(onEmpty).clipboard, 'Lunch at noon?');

  const fresh = { ...initialState(), active: 'l' };
  assert.equal(canCopy(fresh), false);
  assert.equal(copy(fresh), fresh);
  assert.equal(copy(fresh).clipboard, '');
});

test('paste: adds the clipboard to the note of the computer the pointer is on; not available while it is empty', () => {
  const start = initialState('Lunch at noon?');
  assert.equal(canPaste(start), false);
  assert.equal(paste(start), start);

  const copied = copy(start);
  assert.equal(canPaste(copied), true);

  // Copied here, pasted over there.
  const there = paste({ ...copied, active: 'r' });
  assert.equal(note(there, 'r'), 'Lunch at noon?');
  assert.equal(note(there, 'host'), 'Lunch at noon?');
  assert.equal(note(there, 'l'), '');
  assert.equal(there.clipboard, 'Lunch at noon?');

  // Pasting adds to what is there, and the limit still holds.
  const twice = paste(type(there, ' '));
  assert.equal(note(twice), 'Lunch at noon? Lunch at noon?');
  const thrice = paste(type(twice, ' '));
  assert.equal(note(thrice).length, 40);
  assert.equal(note(thrice), 'Lunch at noon? Lunch at noon? Lunch at noon?'.slice(-40));
});
