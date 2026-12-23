// Strings are embedded at build time. No network access or persistent language setting.
use std::collections::BTreeMap;
use std::sync::{LazyLock, OnceLock};

const LANGS: [&str; 6] = ["en", "pt", "fr", "de", "es", "it"];
const CATALOGUE: &str = include_str!("strings.txt");
static LANGUAGE: OnceLock<usize> = OnceLock::new();
static MESSAGES: LazyLock<BTreeMap<&'static str, &'static str>> = LazyLock::new(|| {
    let col = current() + 1;
    CATALOGUE.lines().skip(1).map(|line| {
        let mut fields = line.split('|');
        let key = fields.next().unwrap();
        (key, fields.nth(col - 1).expect("missing translation"))
    }).collect()
});

fn language(tag: &str) -> Option<usize> {
    let name = tag.trim().split(['-', '_', '.', '@']).next()?;
    LANGS.iter().position(|code| code.eq_ignore_ascii_case(name))
}

fn current() -> usize {
    *LANGUAGE.get_or_init(|| sys_locale::get_locales().find_map(|tag| language(&tag)).unwrap_or(0))
}

// A preview can request a language for a single process, without writing preferences.
pub fn preview_locale(tag: &str) {
    let _ = LANGUAGE.set(language(tag).unwrap_or(0));
}

pub fn code() -> &'static str {
    LANGS[current()]
}

pub fn t(key: &str) -> &'static str {
    MESSAGES.get(key).copied().unwrap_or_else(|| panic!("unknown translation {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regional_locales_and_fallback() {
        for (tag, index) in [("en-GB",0), ("PT_br.UTF-8",1), ("pt-PT",1), ("fr_CH",2),
                             ("de-CH",3), ("es-MX",4), ("it_CH@euro",5)] {
            assert_eq!(language(tag),Some(index));
        }
        assert_eq!(["zz-ZZ","fr-CA","pt-PT"].into_iter().find_map(language),Some(2));
        for tag in ["", "C", "zz-ZZ", "english"] {
            assert_eq!(language(tag).unwrap_or(0),0);
        }
    }

    #[test]
    fn translation_catalogue_is_complete() {
        assert_eq!(CATALOGUE.lines().next().unwrap(),format!("key|{}", LANGS.join("|")));
        assert_eq!(MESSAGES.len(), CATALOGUE.lines().count()-1);
        for row in CATALOGUE.lines().skip(1) {
            let cells: Vec<_> = row.split('|').collect();
            assert_eq!(cells.len(), LANGS.len()+1);
            assert!(cells.iter().all(|s| !s.trim().is_empty()));
            assert_eq!(t(cells[0]),cells[current()+1]);
        }
    }
}
