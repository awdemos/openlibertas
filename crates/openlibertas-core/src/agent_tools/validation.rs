use anyhow::{anyhow, Result};

/// Validates that `value` is in the `allowed` list (case-insensitive).
/// Returns an error with `error_template` if not found.
pub fn allowlist(value: &str, allowed: &[&str], error_template: &str) -> Result<()> {
    let normalized = value.to_lowercase();
    if !allowed.contains(&normalized.as_str()) {
        return Err(anyhow!(error_template.replace("{value}", value)));
    }
    Ok(())
}

/// Validates that `value` does not contain any forbidden substring (case-insensitive).
/// Returns an error with `error_template` if a forbidden pattern is found.
pub fn forbidden(value: &str, patterns: &[&str], error_template: &str) -> Result<()> {
    let normalized = value.trim().to_lowercase();
    for pattern in patterns {
        if normalized.contains(pattern) {
            return Err(anyhow!(error_template
                .replace("{pattern}", pattern)
                .replace("{value}", value)));
        }
    }
    Ok(())
}

/// Validates that `value` contains no forbidden *word* (case-insensitive,
/// word-boundary matched). Unlike [`forbidden`], this does not over-block
/// substrings ("boost" no longer trips on "os") and does not under-block
/// whole-word occurrences embedded in punctuation ("os.path" is caught).
/// `error_template` must contain `{pattern}` and/or `{value}`.
pub fn forbidden_words(value: &str, words: &[&str], error_template: &str) -> Result<()> {
    for word in words {
        let escaped = regex::escape(word);
        // Word-boundary match around the (escaped) keyword.
        let re = regex::Regex::new(&format!(r"(?i)\b{}\b", escaped)).unwrap();
        if re.is_match(value) {
            return Err(anyhow!(error_template
                .replace("{pattern}", word)
                .replace("{value}", value)));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_accepts_allowed_value() {
        assert!(allowlist("status", &["status", "diff", "log"], "not allowed: {value}").is_ok());
    }

    #[test]
    fn allowlist_rejects_unknown_value() {
        let result = allowlist("rm", &["status", "diff", "log"], "not allowed: {value}");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("rm"));
    }

    #[test]
    fn allowlist_is_case_insensitive() {
        assert!(allowlist("STATUS", &["status"], "err").is_ok());
    }

    #[test]
    fn forbidden_accepts_safe_value() {
        assert!(forbidden("echo hello", &["rm -rf", "mkfs"], "forbidden: {pattern}").is_ok());
    }

    #[test]
    fn forbidden_rejects_bad_value() {
        let result = forbidden("rm -rf /", &["rm -rf", "mkfs"], "forbidden: {pattern}");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("rm -rf"));
    }

    #[test]
    fn forbidden_is_case_insensitive() {
        let result = forbidden("MKFS", &["mkfs"], "err");
        assert!(result.is_err());
    }

    #[test]
    fn forbidden_words_does_not_over_block_substrings() {
        // "boost" contains "os" but is not the keyword.
        assert!(forbidden_words("boost the parser", &["os"], "err").is_ok());
        // Word boundary: "os" alone is caught.
        assert!(forbidden_words("import os", &["os"], "err").is_err());
        // Punctuation-embedded keyword is caught.
        assert!(forbidden_words("os.path.join", &["os"], "err").is_err());
        // Case-insensitive.
        assert!(forbidden_words("EVAL this", &["eval"], "err").is_err());
    }
}
