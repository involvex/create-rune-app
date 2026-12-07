//! Package name and Android identifier validation.

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "try", "typeof", "unsized", "virtual", "yield", "gen",
];

/// Validates a Cargo package name.
pub fn validate_package_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("package name cannot be empty".into());
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or('\0');
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Err(format!(
            "invalid package name '{name}': must start with an ASCII letter or '_'"
        ));
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!(
            "invalid package name '{name}': only ASCII letters, digits, '-' and '_' are allowed"
        ));
    }
    if RUST_KEYWORDS.contains(&name) {
        return Err(format!(
            "invalid package name '{name}': Rust keyword cannot be used as a package name"
        ));
    }
    Ok(())
}

/// Default Android package id from a Cargo package name.
pub fn default_identifier(pkg_name: &str) -> String {
    let stem = pkg_name.replace('-', "_");
    format!("com.example.{stem}")
}

/// Validates a reverse-DNS Android package identifier.
pub fn validate_identifier(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("identifier cannot be empty".into());
    }
    let parts: Vec<&str> = id.split('.').collect();
    if parts.len() < 2 {
        return Err(format!(
            "invalid identifier '{id}': expected at least two reverse-DNS segments"
        ));
    }
    for part in parts {
        if part.is_empty() {
            return Err(format!("invalid identifier '{id}': empty segment"));
        }
        let mut chars = part.chars();
        let first = chars.next().unwrap_or('\0');
        if !(first.is_ascii_alphabetic() || first == '_') {
            return Err(format!(
                "invalid identifier '{id}': each segment must start with a letter or '_'"
            ));
        }
        if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!(
                "invalid identifier '{id}': segments may only use letters, digits, and '_'"
            ));
        }
    }
    Ok(())
}

/// Title-case a package name for window titles (`my-app` → `My App`).
pub fn display_title(pkg_name: &str) -> String {
    pkg_name
        .split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Cargo lib name for `dev.rune.lib_name` (`my-app` → `my_app`).
pub fn lib_stem(pkg_name: &str) -> String {
    pkg_name.replace('-', "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_name_rules() {
        assert!(validate_package_name("my-app").is_ok());
        assert!(validate_package_name("").is_err());
        assert!(validate_package_name("1bad").is_err());
        assert!(validate_package_name("match").is_err());
    }

    #[test]
    fn identifier_rules() {
        assert!(validate_identifier("com.example.my_app").is_ok());
        assert!(validate_identifier("com").is_err());
        assert!(validate_identifier("com.example.my-app").is_err());
        assert_eq!(default_identifier("my-app"), "com.example.my_app");
    }

    #[test]
    fn title_and_lib() {
        assert_eq!(display_title("my-cool_app"), "My Cool App");
        assert_eq!(lib_stem("my-app"), "my_app");
    }
}
