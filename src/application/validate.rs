//! Input validation — pure rules shared by use cases before persisting.

/// Setting key: dotted lowercase identifier (`ui.tab_bar`).
pub fn setting_key(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    let ok = !t.is_empty()
        && t.chars().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_' || c == '-'
        });
    if ok {
        Ok(t.to_string())
    } else {
        Err("invalid setting key".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_rules() {
        assert!(setting_key("ui.tab_bar").is_ok());
        assert!(setting_key("Bad Key").is_err());
        assert!(setting_key("").is_err());
    }
}
