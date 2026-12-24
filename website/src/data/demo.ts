// The computers of the demo wall on the home page.
//
// This is the only place that says where each computer sits, in which order
// the computers appear, what they are called and which wallpaper they show.
// The rules in src/demo/model.ts read everything from here.
//
// Positions are relative to the host: `col` grows to the right, `row` grows
// downwards. `order` is the order in which RoamKey places computers around the
// host by itself: right, left, below, above, then the four corners.
//
// The names are data and are not translated. The wallpapers are the project's
// own drawings in docs/tour/wallpapers; scripts/sync-media.mjs copies them to
// public/media/wallpapers.
//
// Only erasable TypeScript here (no enums, no namespaces): the unit tests
// import this file with plain `node`.

export type ComputerId = 'host' | 'r' | 'l' | 'd' | 'u' | 'dr' | 'ur' | 'dl' | 'ul';

/** How the sketched desktop inside the screen looks. */
export type ComputerKind = 'mac' | 'pc' | 'linux';

/** A layout is named by the number of computers it shows. */
export type LayoutSize = 3 | 5 | 9;

export interface Computer {
  id: ComputerId;
  /** -1, 0 or 1; the host is at 0. */
  col: number;
  /** -1, 0 or 1; the host is at 0. */
  row: number;
  /** 0 to 8. A layout of size n shows the computers with `order < n`. */
  order: number;
  name: string;
  /** File name in docs/tour/wallpapers, without ".svg". */
  wallpaper: string;
  kind: ComputerKind;
}

export const COMPUTERS: readonly Computer[] = [
  { id: 'host', col: 0, row: 0, order: 0, name: 'Studio Mac', wallpaper: 'studio', kind: 'mac' },
  { id: 'r', col: 1, row: 0, order: 1, name: 'Office PC', wallpaper: 'office', kind: 'pc' },
  { id: 'l', col: -1, row: 0, order: 2, name: 'MacBook', wallpaper: 'macbook', kind: 'mac' },
  { id: 'd', col: 0, row: 1, order: 3, name: 'Build Box', wallpaper: 'forest', kind: 'linux' },
  { id: 'u', col: 0, row: -1, order: 4, name: 'Lab PC', wallpaper: 'harbor', kind: 'pc' },
  { id: 'dr', col: 1, row: 1, order: 5, name: 'Render Mac', wallpaper: 'dunes', kind: 'mac' },
  { id: 'ur', col: 1, row: -1, order: 6, name: 'Mix Desk', wallpaper: 'night', kind: 'linux' },
  { id: 'dl', col: -1, row: 1, order: 7, name: 'Test Bench', wallpaper: 'meadow', kind: 'linux' },
  { id: 'ul', col: -1, row: -1, order: 8, name: 'Front Desk', wallpaper: 'dawn', kind: 'pc' },
];

/** The computer with the keyboard and mouse. */
export const HOST: ComputerId = 'host';

export const LAYOUTS: readonly LayoutSize[] = [3, 5, 9];

/** The layout the demo starts with. */
export const DEFAULT_LAYOUT: LayoutSize = 3;

/** Address of a wallpaper on the site. */
export function wallpaperUrl(computer: Computer): string {
  return `/media/wallpapers/${computer.wallpaper}.svg`;
}
