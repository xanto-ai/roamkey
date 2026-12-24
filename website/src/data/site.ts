// Site constants.
// Nothing here is secret: no server address, no credentials, no device names.

export const SITE_URL = 'https://roamkey.ai';
export const PRODUCT = 'RoamKey';

export const REPO_URL = 'https://github.com/xanto-ai/roamkey';
const BLOB = `${REPO_URL}/blob/main`;

export const CONTACT_EMAIL = 'open@suconnect.com';

export const LICENSE_ID = 'GPL-3.0-or-later';
export const LICENSE_SPDX_URL = 'https://spdx.org/licenses/GPL-3.0-or-later.html';

/** The publisher's own name. Chinese pages use it as is. */
export const PUBLISHER_NATIVE = '小联科技';
/** How the publisher is written on every page that is not Chinese. */
export const PUBLISHER_LATIN = 'Xiaolian Technology';

/** External addresses. Each one is available in texts as a `{name}` placeholder. */
export const LINKS = {
  repoUrl: REPO_URL,
  issuesUrl: `${REPO_URL}/issues`,
  releasesUrl: `${REPO_URL}/releases`,
  licenseUrl: `${BLOB}/LICENSE`,
  noticeUrl: `${BLOB}/NOTICE`,
  guideUrl: `${BLOB}/docs/GUIDE.md`,
  guideStartUrl: `${BLOB}/docs/GUIDE.md#getting-started`,
  guideArrangeUrl: `${BLOB}/docs/GUIDE.md#arranging-computers`,
  guideClipboardUrl: `${BLOB}/docs/GUIDE.md#clipboard-sync`,
  guideFilesUrl: `${BLOB}/docs/GUIDE.md#copying-files`,
  guideHandoverUrl: `${BLOB}/docs/GUIDE.md#changing-the-host`,
  guideLanguageUrl: `${BLOB}/docs/GUIDE.md#language`,
  guideEncryptionUrl: `${BLOB}/docs/GUIDE.md#encryption`,
  guideAllowUrl: `${BLOB}/docs/GUIDE.md#allowing-a-new-computer`,
  guideLoginUrl: `${BLOB}/docs/GUIDE.md#launch-at-login`,
  guideCommandUrl: `${BLOB}/docs/GUIDE.md#macos-command-as-control`,
  guideModifierUrl: `${BLOB}/docs/GUIDE.md#require-a-modifier-to-cross`,
  guideUsageUrl: `${BLOB}/docs/GUIDE.md#usage`,
  guideSecurityUrl: `${BLOB}/docs/GUIDE.md#security-of-automatic-joining`,
  guideOsUrl: `${BLOB}/docs/GUIDE.md#os-support`,
  guideBuildUrl: `${BLOB}/docs/GUIDE.md#dependencies--compiling-from-source`,
  guideInstallUrl: `${BLOB}/docs/GUIDE.md#installation`,
  guideNetworkUrl: `${BLOB}/docs/GUIDE.md#multi-homed-peers-interfaces-latency-locking`,
  guideOfflineUrl: `${BLOB}/docs/GUIDE.md#who-may-control-a-computer`,
  guideIpUrl: `${BLOB}/docs/GUIDE.md#adding-a-computer-by-ip-address`,
  guideMousehopUrl: `${BLOB}/docs/GUIDE.md#upgrading-from-mousehop`,
  mousehopUrl: 'https://github.com/jondkinney/mousehop',
  lanMouseUrl: 'https://github.com/feschber/lan-mouse',
  rustUrl: 'https://www.rust-lang.org/tools/install',
  githubPrivacyUrl:
    'https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement',
} as const;

export type LinkName = keyof typeof LINKS;

/**
 * Commands and other literal text shown in code blocks. They are the same in
 * every language and identical to README.md, so they are not in the text files.
 */
export const BUILD = {
  linuxDeps: 'sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev',
  linuxInstall: 'cargo install --git https://github.com/xanto-ai/roamkey roamkey',
  macos: [
    'brew install libadwaita pkg-config imagemagick librsvg',
    'cargo install cargo-bundle',
    'git clone https://github.com/xanto-ai/roamkey && cd roamkey',
    'scripts/makeicns.sh',
    '(cd roamkey && cargo bundle --release)',
    'scripts/copy-macos-dylib.sh target/release/bundle/osx/RoamKey.app/Contents/MacOS/roamkey',
    'open target/release/bundle/osx',
  ],
} as const;

/**
 * Demo pictures, copied to public/media by scripts/sync-media.mjs.
 * `first` marks a picture that also has a smaller still in public/first
 * (made by sync-media.mjs --first, kept in git) for the first screen.
 */
export const MEDIA = {
  hero: { width: 1280, height: 720, localized: true, first: true },
  setup: { width: 960, height: 600, localized: true },
  arrange: { width: 960, height: 600, localized: true },
  clipboard: { width: 960, height: 600, localized: true },
  files: { width: 960, height: 600, localized: true },
  handover: { width: 960, height: 600, localized: true },
  // One file for every language: it shows the window switching languages.
  languages: { width: 960, height: 600, localized: false },
} as const;

export type MediaName = keyof typeof MEDIA;

export const ICON_PNG = '/media/roamkey-512.png';
export const OG_IMAGE = `${SITE_URL}/og.png`;

/**
 * The questions of the FAQ page, in order, each with the place that has the
 * details: `doc` names a page of this site as `<section>/<address name>`
 * (for example `docs/arranging-computers`) and is linked in the language of
 * the page; without it, `guide` names the section of the manual on GitHub.
 * The words are in the text files (faq.items.<id>.q / .a).
 */
export const FAQ_ITEMS: { id: string; guide?: LinkName; doc?: string }[] = [
  { id: 'network', guide: 'guideNetworkUrl', doc: 'docs/configuration' },
  { id: 'encryption', guide: 'guideEncryptionUrl', doc: 'docs/encryption' },
  { id: 'local', guide: 'guideSecurityUrl', doc: 'blog/encryption-by-default' },
  { id: 'linux', guide: 'guideOsUrl', doc: 'guides/roamkey-on-linux' },
  { id: 'sleep', guide: 'guideOfflineUrl', doc: 'docs/who-may-control' },
  { id: 'modifiers', guide: 'guideCommandUrl', doc: 'docs/configuration' },
  { id: 'monitors', guide: 'guideArrangeUrl', doc: 'docs/arranging-computers' },
  { id: 'related', guide: 'guideMousehopUrl', doc: 'blog/introducing-roamkey' },
  { id: 'free', doc: 'blog/introducing-roamkey' },
  { id: 'clipboard', guide: 'guideClipboardUrl', doc: 'docs/clipboard-sync' },
  { id: 'discovery', guide: 'guideIpUrl', doc: 'guides/computers-cannot-connect' },
  { id: 'update', guide: 'guideInstallUrl', doc: 'docs/installation' },
  { id: 'trust', guide: 'guideSecurityUrl', doc: 'docs/encryption' },
  { id: 'compare', doc: 'compare/software-kvm-overview' },
  { id: 'count', doc: 'guides/three-or-more-computers' },
  { id: 'files', guide: 'guideFilesUrl', doc: 'docs/copying-files' },
];

/** The questions repeated on the home page. */
export const HOME_FAQ = ['network', 'encryption', 'local', 'linux', 'free', 'related'];
