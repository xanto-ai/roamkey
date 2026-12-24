// The 18 languages of the site, in the order the language menu shows them.

export interface Locale {
  /** File name in strings/ and the key used everywhere in the code. */
  code: string;
  /** Address prefix without slashes; empty for English at the root. */
  prefix: string;
  /** Value of `<html lang>` and of `hreflang`. */
  hreflang: string;
  dir: 'ltr' | 'rtl';
  /** The language's name in the language itself. */
  name: string;
  /** Directory below roamkey-i18n/locales with the application's own texts. */
  app: string;
  /** `og:locale`. */
  og: string;
  /** Which set of demo pictures to show: only English and Simplified Chinese exist. */
  media: 'en' | 'zh';
  /** Chinese pages write the publisher's own name; the others its transliteration. */
  chinese: boolean;
  /** Tag for dates. Arabic keeps Western digits so that dates match the version numbers next to them. */
  dateTag: string;
}

function locale(
  code: string,
  hreflang: string,
  name: string,
  og: string,
  extra: Partial<Locale> = {},
): Locale {
  return {
    code,
    prefix: code === 'en' ? '' : code,
    hreflang,
    dir: 'ltr',
    name,
    app: hreflang,
    og,
    media: 'en',
    chinese: false,
    dateTag: hreflang,
    ...extra,
  };
}

export const LOCALES: Locale[] = [
  locale('en', 'en', 'English', 'en_US'),
  locale('zh-hans', 'zh-Hans', '简体中文', 'zh_CN', { media: 'zh', chinese: true }),
  locale('zh-hant', 'zh-Hant', '繁體中文', 'zh_TW', { chinese: true }),
  locale('ja', 'ja', '日本語', 'ja_JP'),
  locale('ko', 'ko', '한국어', 'ko_KR'),
  locale('de', 'de', 'Deutsch', 'de_DE'),
  locale('fr', 'fr', 'Français', 'fr_FR'),
  locale('es', 'es', 'Español', 'es_ES'),
  locale('pt-br', 'pt-BR', 'Português (Brasil)', 'pt_BR'),
  locale('it', 'it', 'Italiano', 'it_IT'),
  locale('nl', 'nl', 'Nederlands', 'nl_NL'),
  locale('pl', 'pl', 'Polski', 'pl_PL'),
  locale('ru', 'ru', 'Русский', 'ru_RU'),
  locale('tr', 'tr', 'Türkçe', 'tr_TR'),
  locale('ar', 'ar', 'العربية', 'ar_AR', { dir: 'rtl', dateTag: 'ar-u-nu-latn' }),
  locale('hi', 'hi', 'हिन्दी', 'hi_IN', { dateTag: 'hi-u-nu-latn' }),
  locale('id', 'id', 'Bahasa Indonesia', 'id_ID'),
  locale('vi', 'vi', 'Tiếng Việt', 'vi_VN'),
];

export const DEFAULT_LOCALE = LOCALES[0];

export function getLocale(code: string): Locale {
  const found = LOCALES.find((l) => l.code === code);
  if (!found) throw new Error(`Unknown language "${code}"`);
  return found;
}

/** The pages every language has. `notfound` is not indexable. */
export const PAGES = ['home', 'download', 'facts', 'faq', 'privacy', 'notfound'] as const;
export type PageId = (typeof PAGES)[number];

export const INDEXABLE_PAGES: PageId[] = ['home', 'download', 'facts', 'faq', 'privacy'];

/**
 * What a page is: one of the fixed pages above, the list of a content section,
 * or an article (see data/content.ts for the last two).
 */
export type PageKind = PageId | 'section' | 'article';

/** Address segment of each page below the language prefix. */
export const PAGE_SLUG: Record<PageId, string> = {
  home: '',
  download: 'download',
  facts: 'facts',
  faq: 'faq',
  privacy: 'privacy',
  notfound: '404',
};
