//! Everything Glide says. The texts are in ui/words, one "name text" line each.

const ENGLISH: &str = include_str!("../ui/words/en.txt");

fn lines(file: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    file.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(' '))
}

fn find(file: &'static str, name: &str) -> Option<&'static str> {
    lines(file).find(|l| l.0 == name).map(|l| l.1)
}

/// The language Glide speaks. Only English so far.
fn language() -> &'static str {
    ENGLISH
}

/// The text with this name, in English when the language does not have it.
pub fn word(name: &'static str) -> &'static str {
    find(language(), name).or_else(|| find(ENGLISH, name)).unwrap_or(name)
}

/// The same for Windows.
pub fn wide(name: &'static str) -> Vec<u16> {
    word(name).encode_utf16().chain([0]).collect()
}

/// All of them for the page, as a script.
pub fn script() -> String {
    let all: String = lines(ENGLISH).map(|(name, _)| format!("{name}:{:?},", word(name))).collect();
    format!("const WORDS={{{all}}}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_one_text() {
        let all: Vec<_> = lines(ENGLISH).collect();
        for (i, (name, text)) in all.iter().enumerate() {
            assert!(name.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{name:?} is no name");
            assert!(!text.trim().is_empty() && !text.contains(['<', '&']), "{name} would upset the page");
            assert!(all[..i].iter().all(|a| a.0 != *name), "{name} is there twice");
        }
    }

    /// A name that is asked for needs a text, and a text that nobody asks for can go.
    #[test]
    fn the_names_in_use_are_the_names_in_the_file() {
        let page = include_str!("../ui/panel.html");
        let code = [include_str!("main.rs"), include_str!("sense.rs"), include_str!("panel.rs")].concat();
        let after = |source: &str, before: &str| -> Vec<String> {
            let starts = source.match_indices(before).filter(|(i, _)| !source.as_bytes()[i - 1].is_ascii_alphanumeric());
            starts.filter_map(|(i, _)| source[i + before.len()..].split(['"', '\'']).next()).map(String::from).collect()
        };
        let in_page = ["data-t=\"", "data-label=\"", "data-title=\"", "t('"].map(|b| after(page, b));
        let in_code = ["word(\"", "wide(\""].map(|b| after(&code, b));
        for name in in_page.iter().chain(&in_code).flatten() {
            assert!(find(ENGLISH, name).is_some(), "{name} has no text");
        }
        for (name, _) in lines(ENGLISH) {
            let used = ['"', '\''].iter().any(|q| [page, &code].iter().any(|s| s.contains(&format!("{q}{name}{q}"))));
            assert!(used, "nobody asks for {name}");
        }
    }

    #[test]
    fn a_missing_text_is_english() {
        assert_eq!(find("size Boyut\n# quit no\n", "quit"), None);
        assert_eq!(find("size Boyut", "size"), Some("Boyut"));
        assert_eq!(word("quit"), "Quit");
    }
}
