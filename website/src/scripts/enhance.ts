// Small improvements on top of pages that already work without any script:
//
//   1. mark the visitor's system, so its download entry becomes the main button
//      (and, on phones and tablets, offer to copy the link for the computer);
//   2. offer the page in the visitor's language, once, without redirecting;
//   3. record a download click with sendBeacon (no cookie, no third party);
//   4. play the demo pictures while they are in view (a still picture is
//      swapped for its animation, and swapped back once it has left; on a
//      slow computer one at a time);
//   5. show the appearance switch of the header and remember the choice.
//
// Nothing here reads or writes a cookie. Two things are stored, both in
// localStorage: whether the language notice was closed, and the appearance
// the visitor picked, when it differs from the system's.

type Os = 'macos' | 'windows' | 'linux' | 'mobile';

function detectOs(): Os | null {
  const nav = navigator as Navigator & { userAgentData?: { platform?: string; mobile?: boolean } };
  const ua = nav.userAgent;

  if (nav.userAgentData?.mobile || /Android|iPhone|iPad|iPod|Mobile/i.test(ua)) return 'mobile';
  // An iPad asking for the desktop site calls itself a Mac, but has a touch screen.
  if (/Macintosh|Mac OS X/i.test(ua)) return nav.maxTouchPoints > 1 ? 'mobile' : 'macos';
  if (/Windows/i.test(ua)) return 'windows';
  if (/Linux|X11|CrOS|BSD/i.test(ua)) return 'linux';

  // A browser that says little in its user agent may still name its platform.
  const platform = nav.userAgentData?.platform || nav.platform || '';
  if (/Mac/i.test(platform)) return 'macos';
  if (/Win/i.test(platform)) return 'windows';
  if (/Linux|X11|CrOS|BSD/i.test(platform)) return 'linux';
  return null;
}

// A slow computer: at most two processor cores or 2 GB of memory, where the
// browser says. The loading script of the demo wall (DemoWall.astro) asks the
// same question on its own; neither waits for the other.
const few = (n?: number) => n != null && n <= 2;
const LOW = few(navigator.hardwareConcurrency) || few((navigator as Navigator & { deviceMemory?: number }).deviceMemory);

// ------------------------------------------------------- 1. download button

function markSystem(): void {
  const os = detectOs();
  if (os) document.documentElement.dataset.os = os;
  if (LOW) document.documentElement.dataset.lowpower = '';

  for (const button of document.querySelectorAll<HTMLButtonElement>('button[data-copy]')) {
    if (!navigator.clipboard) continue;
    const label = button.textContent ?? '';
    button.hidden = false;
    button.addEventListener('click', () => {
      navigator.clipboard.writeText(button.dataset.copy ?? location.href).then(
        () => {
          button.textContent = button.dataset.copied ?? label;
          window.setTimeout(() => (button.textContent = label), 2500);
        },
        () => undefined,
      );
    });
  }
}

// --------------------------------------------------------- 2. language hint

const HINT_KEY = 'roamkey.langHintClosed';

function stored(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function store(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Private mode or storage switched off: the notice simply shows again.
  }
}

/** The site language for a browser language tag, or null when there is none. */
function siteLanguage(tag: string, offered: string[]): string | null {
  const lower = tag.toLowerCase();
  const [language, ...rest] = lower.split('-');
  if (language === 'en') return 'en';
  if (language === 'zh') {
    const traditional = rest.some((part) => ['hant', 'tw', 'hk', 'mo'].includes(part));
    return traditional ? 'zh-Hant' : 'zh-Hans';
  }
  if (language === 'pt') return 'pt-BR';
  return offered.find((code) => code.toLowerCase() === language) ?? null;
}

function offerLanguage(): void {
  const root = document.querySelector<HTMLElement>('[data-lang-hint]');
  if (!root || stored(HINT_KEY)) return;

  const boxes = Array.from(root.querySelectorAll<HTMLElement>('[data-hint]'));
  const offered = boxes.map((box) => box.dataset.hint ?? '');

  // Like the application: the first preferred language the site has wins.
  // If that one is English, the visitor is already on the right page.
  let match: string | null = null;
  for (const tag of navigator.languages?.length ? navigator.languages : [navigator.language]) {
    match = siteLanguage(tag, offered);
    if (match) break;
  }
  if (!match || match === 'en') return;

  const box = boxes.find((candidate) => candidate.dataset.hint === match);
  if (!box) return;
  box.hidden = false;
  root.hidden = false;
  box.querySelector('[data-hint-close]')?.addEventListener('click', () => {
    root.hidden = true;
    store(HINT_KEY, '1');
  });
}

// ------------------------------------------------------- 3. download clicks

function countDownloads(): void {
  document.addEventListener('click', (event) => {
    const link = (event.target as Element | null)?.closest<HTMLAnchorElement>('a[data-dl]');
    if (!link || !navigator.sendBeacon) return;
    // The server answers 204; the request only leaves a line in its access log.
    navigator.sendBeacon(`/b/dl/${link.dataset.dl}`);
  });
}

// -------------------------------------------------------- 4. demo pictures

function animatePictures(): void {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const connection = (navigator as Navigator & { connection?: { saveData?: boolean } }).connection;
  if (connection?.saveData) return;

  // The pictures that are in view now, whether their animation has arrived or not.
  const inView = new Set<HTMLImageElement>();

  const play = (img: HTMLImageElement) => {
    const animation = img.dataset.anim;
    if (!animation || inView.has(img)) return;
    // One at a time on a slow computer: the newest plays and the one before
    // goes back to its still. Nothing takes its place when it leaves.
    if (LOW) inView.forEach(stop);
    inView.add(img);
    // The address of the still, written down once, before the first swap.
    img.dataset.still ??= img.getAttribute('src') ?? '';
    // Load it off screen first, so the still stays until the animation is ready.
    const loader = new Image();
    loader.onload = () => {
      if (inView.has(img)) img.src = animation;
      // Let go of the file. Once the picture has left the view nothing shows
      // the animation any more, so it starts from its first frame next time.
      loader.removeAttribute('src');
    };
    loader.src = animation;
  };

  // An animated picture cannot be paused; showing the still again stops it.
  const stop = (img: HTMLImageElement) => {
    if (!inView.delete(img)) return;
    const still = img.dataset.still;
    if (still && img.getAttribute('src') !== still) img.src = still;
  };

  const first = document.querySelector<HTMLImageElement>('img[data-anim][data-anim-now]');

  const start = () => {
    if (!('IntersectionObserver' in window)) {
      if (first) play(first);
      return;
    }
    // In both directions: a picture plays from a little before it scrolls
    // into view until it is that far out again. Not before on a slow computer,
    // or the only one playing would be one that cannot be seen yet.
    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          const img = entry.target as HTMLImageElement;
          if (entry.isIntersecting) play(img);
          else stop(img);
        }
      },
      { rootMargin: LOW ? '0px' : '200px 0px' },
    );
    document
      .querySelectorAll<HTMLImageElement>('img[data-anim]')
      .forEach((img) => observer.observe(img));
  };

  // After the page has loaded and the still picture has been painted: the
  // still is what the first paint shows. On a fast connection the animation
  // would otherwise arrive before that paint and become the largest paint.
  const afterPaint = () => {
    const paint = () => requestAnimationFrame(() => requestAnimationFrame(() => start()));
    if (first && typeof first.decode === 'function') first.decode().then(paint, paint);
    else paint();
  };
  if (document.readyState === 'complete') afterPaint();
  else window.addEventListener('load', afterPaint, { once: true });
}

// ------------------------------------------------------------ 5. appearance

const THEME_KEY = 'roamkey.theme';

function switchAppearance(): void {
  // One in the header bar and one in the menu; CSS shows one of the two.
  const buttons = document.querySelectorAll<HTMLButtonElement>('button[data-theme-toggle]');
  const root = document.documentElement;
  const dark = window.matchMedia('(prefers-color-scheme: dark)');
  const system = () => (dark.matches ? 'dark' : 'light');
  // Where a click leads: the opposite of what is shown now. <html data-theme>
  // holds the visitor's choice (the inline script in Head.astro put a stored
  // one there before the first paint); without it the system decides.
  const next = () => ((root.dataset.theme ?? system()) === 'dark' ? 'light' : 'dark');
  const show = () => {
    const to = next();
    for (const button of buttons) {
      button.dataset.next = to;
      const label = to === 'dark' ? button.dataset.toDark : button.dataset.toLight;
      if (label) button.setAttribute('aria-label', label);
    }
  };
  const pick = () => {
    const to = next();
    try {
      if (to === system()) {
        // Same as the system: forget the choice and follow the system again.
        delete root.dataset.theme;
        localStorage.removeItem(THEME_KEY);
      } else {
        root.dataset.theme = to;
        localStorage.setItem(THEME_KEY, to);
      }
    } catch {
      // Storage switched off: the choice holds for this page only.
    }
    show();
  };

  show();
  for (const button of buttons) {
    button.addEventListener('click', pick);
    button.hidden = false;
  }
  // The system changed: without a choice of the visitor's the buttons follow.
  dark.addEventListener?.('change', show);
}

// The transition of the way out never runs on a page that is kept for "back"
// and "forward": its "ready" is rejected. Nobody waits for it here, so say so,
// or Chrome reports "Transition was aborted" in the console.
window.addEventListener('pageswap', (event) => {
  const leaving = (event as Event & { viewTransition?: { ready: Promise<unknown> } | null }).viewTransition;
  leaving?.ready.catch(() => undefined);
});

markSystem();
offerLanguage();
countDownloads();
animatePictures();
switchAppearance();
