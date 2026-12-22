//! Prints the system's language list and the UI language picked from it.
//! Takes no arguments of its own, so on macOS a list can be passed with
//! `-AppleLanguages '(ja)'`.

fn main() {
    let locales: Vec<String> = sys_locale::get_locales().collect();
    println!("system locales: {locales:?}");
    for locale in &locales {
        let matched = roamkey_i18n::match_locale(locale).map_or("-", |l| l.tag());
        println!("  {locale} -> {matched}");
    }
    println!("ui language: {}", roamkey_i18n::system_language().tag());
}
