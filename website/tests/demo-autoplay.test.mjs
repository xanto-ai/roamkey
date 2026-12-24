// Unit tests for the steps of the example the demo wall plays by itself
// (src/demo/autoplay.ts). Run with: pnpm --dir website test
//
// Only the list of steps is looked at here; nothing is played. The steps are
// walked the way the player walks them, with the rules of src/demo/model.ts
// deciding what is next to what.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { script } from '../src/demo/autoplay.ts';
import { members, route } from '../src/demo/model.ts';

/**
 * Walks a round: where the pointer is after every step, with how many
 * computers, and what was done there. Fails on a step the wall cannot do.
 */
function walk(steps, layout, from = 'host') {
  let at = from;
  const seen = [];
  for (const step of steps) {
    if ('layout' in step) {
      layout = step.layout;
      // A computer that leaves the wall sends the pointer back to the host.
      if (!members(layout).some((c) => c.id === at)) at = 'host';
      seen.push({ layout, at, did: 'layout' });
    } else if ('go' in step) {
      const way = route(layout, at, step.go);
      assert.ok(way.length > 0, `${step.go} is not on a wall of ${layout}`);
      assert.ok(way.length <= 2, `${at} to ${step.go} is not one shared edge on a wall of ${layout}`);
      at = step.go;
      seen.push({ layout, at, did: step.to ? `go to ${step.to}` : 'go' });
    } else if ('click' in step) {
      seen.push({ layout, at, did: step.click });
    } else if ('write' in step) {
      seen.push({ layout, at, did: 'write' });
    } else if ('reset' in step) {
      seen.push({ layout, at, did: 'reset' });
    } else {
      assert.ok(step.rest > 0, 'a rest takes some time');
    }
  }
  return seen;
}

const layoutsOf = (seen) => seen.filter((s) => s.did === 'layout').map((s) => s.layout);
const did = (seen, what) => seen.filter((s) => s.did === what);

test('the example grows the wall from 3 to 5 to 9 and goes back to 3', () => {
  const seen = walk(script(3, true), 3);
  assert.deepEqual(layoutsOf(seen), [3, 5, 9, 3]);
});

test('every move of the growing example crosses one shared edge', () => {
  // walk() fails on any move that is not to a neighbor on the wall of that moment.
  for (const start of [3, 5, 9]) walk(script(start, true), 3);
});

test('act 1 happens with three computers: type on the right, copy on the host, paste on the left', () => {
  const seen = walk(script(3, true), 3);
  const grown = seen.findIndex((s) => s.did === 'layout' && s.layout === 5);
  const act = seen.slice(0, grown);
  assert.deepEqual(did(act, 'write').map((s) => s.at), ['r']);
  assert.deepEqual(did(act, 'copy').map((s) => s.at), ['host']);
  assert.deepEqual(did(act, 'paste').map((s) => s.at), ['l']);
  assert.ok(act.every((s) => s.layout === 3));
});

test('a button is pressed only after the pointer went to that button', () => {
  for (const steps of [script(3, true), script(3, false), script(5, false), script(9, false)]) {
    steps.forEach((step, i) => {
      if (!('click' in step)) return;
      const before = steps[i - 1];
      assert.ok('go' in before && before.to === step.click, `step ${i} presses ${step.click} without going there`);
    });
  }
});

test('the wall grows while the pointer rests on the host', () => {
  const seen = walk(script(3, true), 3);
  for (const s of seen) if (s.did === 'layout') assert.equal(s.at, 'host');
});

test('with five computers the pointer goes from the host to a new one and back', () => {
  const seen = walk(script(3, true), 3);
  const five = seen.filter((s) => s.layout === 5).map((s) => s.at);
  assert.ok(five.includes('d') || five.includes('u'));
  assert.equal(five[0], 'host');
  assert.equal(five.at(-1), 'host');
});

test('with nine computers the pointer visits a corner and returns the way it came', () => {
  const seen = walk(script(3, true), 3);
  const nine = seen.filter((s) => s.layout === 9 && s.did === 'go').map((s) => s.at);
  const corner = nine.findIndex((id) => ['dr', 'ur', 'dl', 'ul'].includes(id));
  assert.ok(corner > 0, 'no corner is visited');
  const out = nine.slice(0, corner);
  const back = nine.slice(corner + 1);
  assert.deepEqual(back, [...out.toReversed(), 'host']);
});

test('a round ends with three computers and the notes put back', () => {
  const steps = script(3, true);
  const last = steps.findLastIndex((step) => 'layout' in step);
  assert.deepEqual(steps[last], { layout: 3 });
  assert.ok(steps.slice(last).some((step) => 'reset' in step));
  assert.ok('reset' in steps[0], 'a round starts from the notes as they were');
});

test('a round that begins on a bigger wall first returns to three', () => {
  const steps = script(9, true);
  const first = steps.find((step) => 'layout' in step);
  assert.deepEqual(first, { layout: 3 });
  // The pointer may be on a corner then; it is sent to the host and goes on.
  walk(steps, 9, 'ul');
});

test('where the wall may not grow the example keeps the number of computers', () => {
  for (const layout of [3, 5, 9]) {
    const steps = script(layout, false);
    assert.equal(steps.filter((step) => 'layout' in step).length, 0);
    const seen = walk(steps, layout);
    assert.ok(seen.every((s) => s.layout === layout));
    assert.deepEqual(did(seen, 'write').map((s) => s.at), ['r']);
  }
  // More computers, more to show.
  const visited = (layout) => new Set(walk(script(layout, false), layout).map((s) => s.at));
  assert.ok(!visited(3).has('d'));
  assert.ok(visited(5).has('d'));
  assert.ok(visited(9).has('ur'));
});

test('on a slow computer the example stays with three computers and plays act 1 alone', () => {
  const steps = script(3, true, true);
  const seen = walk(steps, 3);
  // The only number it asks for is three; it never adds a computer.
  assert.deepEqual(layoutsOf(seen), [3]);
  assert.ok(seen.every((s) => s.layout === 3));
  assert.deepEqual(new Set(seen.map((s) => s.at)), new Set(['host', 'r', 'l']));
  assert.deepEqual(did(seen, 'write').map((s) => s.at), ['r']);
  assert.deepEqual(did(seen, 'copy').map((s) => s.at), ['host']);
  assert.deepEqual(did(seen, 'paste').map((s) => s.at), ['l']);
  assert.ok('reset' in steps[0], 'a round starts from the notes as they were');
  steps.forEach((step, i) => {
    if ('click' in step) assert.equal(steps[i - 1].to, step.click);
  });
});

test('on a slow computer a round that begins on a bigger wall returns to three and stays', () => {
  for (const start of [5, 9]) {
    const steps = script(start, true, true);
    assert.deepEqual(steps.find((step) => 'layout' in step), { layout: 3 });
    // The pointer may be on a corner then; it is sent to the host and goes on.
    const seen = walk(steps, start, start === 9 ? 'ul' : 'd');
    assert.deepEqual(layoutsOf(seen), [3]);
  }
});

test('on a slow computer, where the number may not change, act 1 is all that plays', () => {
  for (const layout of [3, 5, 9]) {
    const steps = script(layout, false, true);
    assert.equal(steps.filter((step) => 'layout' in step).length, 0);
    const seen = walk(steps, layout);
    assert.deepEqual(new Set(seen.map((s) => s.at)), new Set(['host', 'r', 'l']));
  }
});

test('a computer that is not slow gets the same rounds as before', () => {
  for (const layout of [3, 5, 9]) {
    for (const grows of [true, false]) {
      assert.deepEqual(script(layout, grows, false), script(layout, grows));
    }
  }
  assert.notDeepEqual(script(3, true, true), script(3, true));
});
