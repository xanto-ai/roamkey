// The demo wall of the home page, in the browser: takes the visitor's mouse,
// finger and keys, asks the rules in model.ts what they mean, and shows the
// result in the markup written by components/DemoWall.astro.
//
// - No rule is decided here. Which computers share an edge, the way from one
//   to another and what typing does all come from model.ts.
// - Nothing is locked or taken away from the page. The system pointer is only
//   hidden by the stylesheet while the demo is "live", keys with Ctrl, Meta or
//   Alt are never looked at, and Esc or leaving the stage gives everything
//   back.
// - The visitor's clipboard is neither read nor written. Text pasted or
//   dropped into the hidden input is thrown away.
// - A frame is requested only when the pointer has to be drawn somewhere
//   else. Out of view or in a background tab the demo is "paused": no frame,
//   no timer.
// - Every word shown comes from the page (data attributes on the root).

import { COMPUTERS } from '../data/demo.ts';
import type { ComputerId, LayoutSize } from '../data/demo.ts';
import { createAutoplay } from './autoplay.ts';
import type { Act } from './autoplay.ts';
import {
  backspace,
  canCopy,
  canPaste,
  copy,
  grid,
  initialState,
  moveTo,
  neighbor,
  note,
  paste,
  setLayout,
  type as write,
} from './model.ts';
import type { DemoMode, DemoState, Direction } from './model.ts';

interface Tile {
  el: HTMLElement;
  screen: HTMLElement;
  note: HTMLElement;
  copy: HTMLElement;
  paste: HTMLElement;
  name: string;
  col: number;
  row: number;
}

const ARROWS: Record<string, Direction | undefined> = {
  ArrowRight: 'right',
  ArrowLeft: 'left',
  ArrowDown: 'down',
  ArrowUp: 'up',
};

/** Nothing happened for this long: play the example. */
const IDLE = 6000;
/** One computer in between takes this long; a longer way is not slower than ROUTE. */
const HOP = 100;
const ROUTE = 210;
/**
 * Computers that join or leave the wall start this far apart: briskly when
 * the visitor asked for them, at leisure when the example shows how the wall
 * grows. APPEAR is the transition of one computer in demo.css.
 */
const STAGGER = 80;
const STAGGER_EXAMPLE = 240;
const APPEAR = 500;
/** Narrower than this, nine computers are too small: the example keeps to what is there. */
const NARROW = '(max-width: 359.98px)';

/** Makes the demo wall inside `root` work. Throws when the markup is not as expected. */
export function start(root: HTMLElement): void {
  const find = <T extends HTMLElement>(selector: string, within: ParentNode = root): T => {
    const el = within.querySelector<T>(selector);
    if (!el) throw new Error(`demo: ${selector} is missing`);
    return el;
  };

  const stage = find('[data-demo-stage]');
  const pointer = find('[data-demo-pointer]');
  const input = find<HTMLInputElement>('[data-demo-input]');
  const status = find('[data-demo-status]');
  const buttons: Record<Act, HTMLButtonElement> = {
    copy: find<HTMLButtonElement>('button[data-demo-copy]'),
    paste: find<HTMLButtonElement>('button[data-demo-paste]'),
  };
  const radios = Array.from(root.querySelectorAll<HTMLInputElement>('input[name="demo-layout"]'));

  const tiles = new Map<ComputerId, Tile>();
  for (const c of COMPUTERS) {
    const el = find(`[data-computer="${c.id}"]`, stage);
    tiles.set(c.id, {
      el,
      screen: find('[data-screen]', el),
      note: find('[data-note]', el),
      copy: find('[data-act="copy"]', el),
      paste: find('[data-act="paste"]', el),
      name: find('[data-name]', el).textContent ?? '',
      col: c.col,
      row: c.row,
    });
  }
  const tile = (id: ComputerId): Tile => tiles.get(id)!;

  let state: DemoState = initialState(tile('host').note.textContent ?? '');
  let mode: DemoMode = 'static';

  /** A mouse is over the stage, or a finger is on it. */
  let inside = false;
  /** The finger that is on the stage, or -1. */
  let finger = -1;
  let tap: { x: number; y: number; at: number } | null = null;
  /** Esc was pressed: wait for the mouse to come in again, or for focus. */
  let released = false;
  /** The keyboard was used since the hidden input got focus. */
  let keys = false;
  let seen = true;
  /** An input method is composing; and what it committed last, for a moment. */
  let composing = false;
  let committed: string | null = null;

  let idleTimer = 0;
  let frame = 0;
  let glide = 0;

  // ------------------------------------------------------------- showing

  const say = (key: string, name = ''): void => {
    status.textContent = (root.dataset[key] ?? '').replace('{name}', name);
  };

  function pulse(el: HTMLElement): void {
    el.setAttribute('data-pulse', '');
    window.setTimeout(() => el.removeAttribute('data-pulse'), 170);
  }

  function showNotes(): void {
    for (const [id, t] of tiles) {
      const text = note(state, id);
      if (t.note.textContent !== text) t.note.textContent = text;
      t.copy.toggleAttribute('data-off', !text);
      t.paste.toggleAttribute('data-off', !state.clipboard);
    }
    buttons.copy.disabled = !canCopy(state);
    buttons.paste.disabled = !canPaste(state);
  }

  function apply(next: DemoState): void {
    const prev = state;
    state = next;
    if (prev.active !== next.active) {
      tile(prev.active).el.removeAttribute('data-on');
      tile(next.active).el.setAttribute('data-on', '');
      root.dataset.active = next.active;
    }
    if (prev.active !== next.active || prev.notes !== next.notes || prev.clipboard !== next.clipboard) {
      showNotes();
    }
  }

  /** Puts the tip of the pointer where the state says, on its screen. */
  function paint(): void {
    frame = 0;
    const box = stage.getBoundingClientRect();
    const screen = tile(state.active).screen.getBoundingClientRect();
    const x = screen.left - box.left + state.fx * screen.width;
    const y = screen.top - box.top + state.fy * screen.height;
    pointer.style.transitionDuration = `${glide}ms`;
    pointer.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`;
    glide = 0;
  }

  /** Asks for one frame to draw the pointer; `ms` lets it glide there. */
  function draw(ms = 0): void {
    glide = ms;
    if (!frame && mode !== 'paused') frame = requestAnimationFrame(paint);
  }

  function place(id: ComputerId, fx: number, fy: number, ms: number, announce: boolean): void {
    const crossed = id !== state.active;
    apply({ ...state, active: id, fx, fy });
    if (crossed && announce) say('sayOn', tile(id).name);
    draw(ms);
  }

  // ----------------------------------------------------- following a position

  let hops: number[] = [];
  let hopping = false;
  let waiting: [number, number] | null = null;
  let arrived: (() => void) | null = null;

  function stopHops(): void {
    hops.forEach((id) => window.clearTimeout(id));
    hops = [];
    hopping = false;
    waiting = null;
    arrived = null;
  }

  /**
   * The pointer for a position of the visitor on the stage (0 to 1 both ways).
   * A computer that shares no edge with the current one is reached through
   * the ones in between, one after the other, so that every crossing on the
   * wall is one the product makes.
   */
  function follow(x: number, y: number): void {
    if (hopping) {
      waiting = [x, y];
      return;
    }
    const move = moveTo(state.layout, state.active, x, y);
    if (!move) return;
    const { path } = move;
    if (path.length < 3) {
      place(move.id, move.fx, move.fy, 0, true);
      return;
    }
    hopping = true;
    const step = Math.min(HOP, ROUTE / (path.length - 2));
    const arrive = (i: number): void => {
      if (i < path.length - 1) {
        place(path[i], 0.5, 0.5, step, false);
        return;
      }
      const [next, then] = [waiting, arrived];
      stopHops();
      place(move.id, move.fx, move.fy, step, true);
      if (next) follow(...next);
      then?.();
    };
    arrive(1);
    for (let i = 2; i < path.length; i += 1) {
      hops.push(window.setTimeout(() => arrive(i), (i - 1) * step));
    }
  }

  const where = (e: PointerEvent): [number, number] => {
    const box = stage.getBoundingClientRect();
    return [(e.clientX - box.left) / box.width, (e.clientY - box.top) / box.height];
  };

  // ------------------------------------------------------- copy and paste

  /** The middle of a button drawn on a screen, 0 to 1 on that screen. */
  function spot(id: ComputerId, act: Act): [number, number] {
    const t = tile(id);
    const screen = t.screen.getBoundingClientRect();
    const button = t[act].getBoundingClientRect();
    return [
      (button.left + button.width / 2 - screen.left) / screen.width,
      (button.top + button.height / 2 - screen.top) / screen.height,
    ];
  }

  function press(act: Act, announce = true): void {
    pulse(pointer);
    if (act === 'copy' ? !canCopy(state) : !canPaste(state)) return;
    pulse(tile(state.active)[act]);
    apply(act === 'copy' ? copy(state) : paste(state));
    if (announce) say(act === 'copy' ? 'sayCopied' : 'sayPasted', tile(state.active).name);
  }

  /** A click of the demo's pointer: on a button when its tip is on one. */
  function click(): void {
    const t = tile(state.active);
    const screen = t.screen.getBoundingClientRect();
    const x = screen.left + state.fx * screen.width;
    const y = screen.top + state.fy * screen.height;
    for (const act of ['copy', 'paste'] as const) {
      const b = t[act].getBoundingClientRect();
      if (x >= b.left && x <= b.right && y >= b.top && y <= b.bottom) return press(act);
    }
    pulse(pointer);
  }

  // -------------------------------------------------------------- example

  /** Notes and clipboard as they were before the example began. */
  let before: Pick<DemoState, 'notes' | 'clipboard'> | null = null;

  const auto = createAutoplay(
    {
      layout: () => state.layout,
      grows: () => !window.matchMedia(NARROW).matches,
      resize: (layout) => changeLayout(layout, false),
      at: () => ({ id: state.active, fx: state.fx, fy: state.fy }),
      move: (id, fx, fy, ms) => place(id, fx, fy, ms, false),
      write: (text) => apply(write(state, text)),
      spot,
      click: (act) => press(act, false),
      reset: () => {
        if (before) apply({ ...state, ...before });
      },
    },
    root.dataset.typed ?? '',
    // A slow computer, marked by the script that loaded this one (DemoWall.astro).
    document.documentElement.hasAttribute('data-lowpower'),
  );

  function example(): void {
    if (mode !== 'idle') return;
    before = { notes: state.notes, clipboard: state.clipboard };
    say('sayAuto');
    auto.start();
    refresh();
  }

  /**
   * The visitor does something: the example makes way at once. The wall keeps
   * the number of computers it has just then; the notes are the visitor's own
   * again.
   */
  function takeOver(): void {
    if (!auto.running) return;
    auto.stop();
    before = null;
    status.textContent = '';
  }

  // ----------------------------------------------------------------- mode

  function refresh(): void {
    const next: DemoMode =
      !seen || document.hidden
        ? 'paused'
        : auto.running
          ? 'auto'
          : (inside && !released) || keys
            ? 'live'
            : 'idle';
    window.clearTimeout(idleTimer);
    if (next !== mode) {
      const was = mode;
      mode = next;
      if (next === 'paused') {
        takeOver();
        stopHops();
        cancelAnimationFrame(frame);
        frame = 0;
      }
      root.dataset.demoState = next;
      if (was === 'paused') draw();
    }
    if (mode === 'idle') idleTimer = window.setTimeout(example, IDLE);
  }

  /** Esc: everything goes back to the page until the visitor comes again. */
  function letGo(): void {
    takeOver();
    stopHops();
    released = true;
    keys = false;
    say('sayReleased');
    const focused = document.activeElement;
    if (focused === input || focused === stage) (focused as HTMLElement).blur();
    refresh();
  }

  // --------------------------------------------------------- mouse and touch

  const focusInput = (): void => {
    if (document.activeElement !== input) input.focus({ preventScroll: true });
  };

  stage.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'touch') {
      finger = e.pointerId;
      tap = { x: e.clientX, y: e.clientY, at: e.timeStamp };
      inside = true;
    } else {
      if (e.button !== 0) return;
      released = false;
      inside = true;
      root.removeAttribute('data-ring');
      focusInput();
    }
    takeOver();
    follow(...where(e));
    refresh();
    if (e.pointerType !== 'touch') click();
  });

  // Keeps the focus where it is and starts no text selection or image drag.
  stage.addEventListener('mousedown', (e) => e.preventDefault());

  stage.addEventListener('pointermove', (e) => {
    if (e.pointerType === 'touch') {
      if (e.pointerId !== finger) return;
      if (tap && Math.hypot(e.clientX - tap.x, e.clientY - tap.y) > 10) tap = null;
    } else if (released) {
      // Let go with Esc and still here: the example waits, nothing follows.
      takeOver();
      refresh();
      return;
    } else if (!inside) {
      inside = true;
      root.removeAttribute('data-ring');
      // Typing goes to the computer under the pointer straight away.
      focusInput();
    }
    takeOver();
    follow(...where(e));
    refresh();
  });

  const lift = (e: PointerEvent): void => {
    if (e.pointerType !== 'touch' || e.pointerId !== finger) return;
    if (e.type === 'pointerup' && tap && e.timeStamp - tap.at < 500) {
      // A tap. On a button drawn on a screen it goes to that button; anywhere
      // else it is a click where the pointer is. Only a tap brings up the
      // keyboard of a phone, a drag never does.
      const drawn = (e.target as Element | null)?.closest<HTMLElement>('[data-act]');
      const owner = drawn?.closest<HTMLElement>('[data-computer]:not([data-absent])');
      if (drawn && owner) {
        const id = owner.dataset.computer as ComputerId;
        const act = drawn.dataset.act as Act;
        const [fx, fy] = spot(id, act);
        const cells = grid(state.layout);
        const t = tile(id);
        follow((t.col - cells.minCol + fx) / cells.cols, (t.row - cells.minRow + fy) / cells.rows);
        if (hopping) arrived = () => press(act);
        else press(act);
      } else {
        click();
      }
      focusInput();
    }
    finger = -1;
    inside = false;
    tap = null;
    refresh();
  };
  stage.addEventListener('pointerup', lift);
  stage.addEventListener('pointercancel', lift);

  stage.addEventListener('pointerleave', (e) => {
    if (e.pointerType === 'touch') return;
    // The pointer waits at the edge that faces the mouse.
    if (inside && !released) follow(...where(e));
    inside = false;
    released = false;
    if (document.activeElement === input) input.blur();
    refresh();
  });

  // ------------------------------------------------------------- keyboard

  // The stage is the tab stop; the hidden input inside it takes the keys.
  // While the input has the focus the stage leaves the tab order, so that
  // Shift+Tab goes on to what comes before the stage.
  stage.addEventListener('focus', () => input.focus({ preventScroll: true }));
  input.addEventListener('focus', () => {
    stage.tabIndex = -1;
    released = false;
    if (!inside) root.setAttribute('data-ring', '');
    takeOver();
    refresh();
  });
  input.addEventListener('blur', () => {
    stage.tabIndex = 0;
    keys = false;
    composing = false;
    root.removeAttribute('data-ring');
    refresh();
  });

  stage.addEventListener('keydown', (e) => {
    // Browser shortcuts, and the keys of an input method, are not ours.
    if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing || composing) return;
    const direction = ARROWS[e.key];
    if (direction) {
      e.preventDefault();
      takeOver();
      stopHops();
      keys = true;
      const to = neighbor(state.layout, state.active, direction);
      if (to) place(to, 0.5, 0.5, 180, true);
      else say('sayEdge');
      refresh();
    } else if (e.key === 'Escape') {
      letGo();
    } else if (e.key === 'Backspace') {
      e.preventDefault();
      takeOver();
      keys = true;
      apply(backspace(state));
      refresh();
    }
  });

  // Text comes from the hidden input, which is the only way to get what an
  // input method (Chinese, Japanese, …) produces. While it composes nothing
  // is written; what it commits is written once. Browsers differ in whether
  // an "input" event follows "compositionend", hence `committed`.
  function enter(text: string): void {
    if (!text) return;
    takeOver();
    keys = true;
    apply(write(state, text));
    refresh();
  }

  input.addEventListener('compositionstart', () => {
    composing = true;
  });
  input.addEventListener('compositionend', (e) => {
    composing = false;
    committed = e.data;
    input.value = '';
    enter(e.data);
    window.setTimeout(() => {
      committed = null;
    }, 0);
  });
  input.addEventListener('input', (e) => {
    if (composing) return;
    const text = input.value;
    input.value = '';
    // Pasted or dropped text is the visitor's own: it is not looked at.
    if (text === committed || ((e as InputEvent).inputType ?? '').startsWith('insertFrom')) return;
    enter(text);
  });
  input.addEventListener('beforeinput', (e) => {
    // Phones send no usable key event for Backspace.
    if (!composing && e.inputType === 'deleteContentBackward') {
      e.preventDefault();
      takeOver();
      keys = true;
      apply(backspace(state));
      refresh();
    }
  });

  // --------------------------------------------------------------- controls

  /**
   * Shows `next` computers. `own` says the visitor picked the number; the
   * example changes it as well, and then nothing is taken from the visitor:
   * a finger can only be kept from scrolling the page (data-hold, see
   * demo.css) on a wall of 5 or 9 that the visitor asked for.
   * Answers the time until the last computer has come or gone.
   */
  function changeLayout(next: LayoutSize, own: boolean): number {
    const prev = state.layout;
    root.toggleAttribute('data-hold', own && next !== 3);
    if (next === prev) return 0;
    if (own) takeOver();
    stopHops();
    apply(setLayout(state, next));
    root.dataset.layout = String(next);
    for (const radio of radios) radio.checked = Number(radio.value) === next;
    const grows = next > prev;
    const apart = own ? STAGGER : STAGGER_EXAMPLE;
    for (const c of COMPUTERS) {
      const { el } = tile(c.id);
      const changes = c.order >= Math.min(prev, next) && c.order < Math.max(prev, next);
      // In the order of placement when they join, the other way round when they leave.
      el.style.transitionDelay = changes ? `${(grows ? c.order - prev : prev - 1 - c.order) * apart}ms` : '';
      el.toggleAttribute('data-absent', c.order >= next);
      if (c.order >= next) el.setAttribute('aria-hidden', 'true');
      else el.removeAttribute('aria-hidden');
    }
    draw(250);
    refresh();
    return (Math.abs(next - prev) - 1) * apart + APPEAR;
  }

  for (const radio of radios) {
    // "change" for a new number; "click" as well, because picking the number
    // the example has just grown to changes nothing and is still a choice.
    const choose = (): void => {
      if (!radio.checked) return;
      takeOver();
      changeLayout(Number(radio.value) as LayoutSize, true);
      refresh();
    };
    radio.addEventListener('change', choose);
    radio.addEventListener('click', choose);
  }
  for (const act of ['copy', 'paste'] as const) {
    buttons[act].addEventListener('click', () => {
      takeOver();
      press(act);
      refresh();
    });
  }

  // ----------------------------------------------------- pause and resume

  new IntersectionObserver((entries) => {
    seen = entries[entries.length - 1].isIntersecting;
    refresh();
  }).observe(stage);
  document.addEventListener('visibilitychange', refresh);
  if ('ResizeObserver' in window) new ResizeObserver(() => draw()).observe(stage);

  // ------------------------------------------------------------------ begin

  tile(state.active).el.setAttribute('data-on', '');
  showNotes();
  // A browser may bring back the layout the visitor chose before a reload.
  const chosen = Number(radios.find((radio) => radio.checked)?.value);
  if (chosen === 5 || chosen === 9) changeLayout(chosen, true);
  root.querySelector('[data-demo-skip]')?.removeAttribute('hidden');
  find('[data-demo-live]').hidden = false;
  paint();
  refresh();
}
