// "What works where", the same table as in README.md. The words are in the
// text files (home.support.*); this file only says which cell shows which text
// and how it is marked.

export type SupportState = 'yes' | 'limited' | 'no';

export interface SupportCell {
  state: SupportState;
  /** Key below `home.support.cell`. */
  text: 'yes' | 'waylandNotX11' | 'waylandAndX11' | 'filesWindows' | 'notYet' | 'notTested';
}

export interface SupportRow {
  /** Key below `home.support.row`. */
  id: 'control' | 'controlled' | 'clipboard' | 'files' | 'arrange';
  macos: SupportCell;
  windows: SupportCell;
  linux: SupportCell;
}

export const SUPPORT_SYSTEMS = ['macos', 'windows', 'linux'] as const;

const yes: SupportCell = { state: 'yes', text: 'yes' };

export const SUPPORT_ROWS: SupportRow[] = [
  {
    id: 'control',
    macos: yes,
    windows: yes,
    linux: { state: 'limited', text: 'waylandNotX11' },
  },
  {
    id: 'controlled',
    macos: yes,
    windows: yes,
    linux: { state: 'yes', text: 'waylandAndX11' },
  },
  { id: 'clipboard', macos: yes, windows: yes, linux: yes },
  {
    id: 'files',
    macos: yes,
    windows: { state: 'limited', text: 'filesWindows' },
    linux: { state: 'no', text: 'notYet' },
  },
  {
    id: 'arrange',
    macos: yes,
    windows: yes,
    linux: { state: 'limited', text: 'notTested' },
  },
];
