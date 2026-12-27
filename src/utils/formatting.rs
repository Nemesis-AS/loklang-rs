use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

pub fn normalize_name<S: AsRef<str>>(name: S) -> String {
    let s: &str = name.as_ref();

    s.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
