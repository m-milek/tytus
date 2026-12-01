use super::service::NodeError;
use crate::platform::crypto::normalize_passphrase;

pub fn validate_name(name: &str) -> Result<(), NodeError> {
    if !(1_usize..=64_usize).contains(&name.chars().count()) {
        return Err(NodeError::Invalid("invalid name length"));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(NodeError::Invalid("invalid characters in name"));
    }
    Ok(())
}

pub fn validate_passphrase(passphrase: &str) -> Result<(), NodeError> {
    if !(15_usize..=1024_usize).contains(&normalize_passphrase(passphrase).chars().count()) {
        return Err(NodeError::Invalid("invalid passphrase length"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_passphrase_characters() {
        assert!(validate_passphrase("zażółćgęśląjaźń").is_ok());
        assert!(validate_passphrase("zażółćgęśląjaź").is_err());
    }

    #[test]
    fn counts_characters_after_normalization() {
        let decomposed_passphrase = "z\u{0307}".repeat(15);
        assert_eq!(decomposed_passphrase.chars().count(), 30);
        assert!(validate_passphrase(&decomposed_passphrase).is_ok());
        assert!(validate_passphrase(&"z\u{0307}".repeat(14)).is_err());
    }

    #[test]
    fn rejects_empty_passphrase() {
        assert!(validate_passphrase("").is_err());
    }

    #[test]
    fn accepts_passphrase_at_minimum_length() {
        assert!(validate_passphrase(&"a".repeat(15)).is_ok());
        assert!(validate_passphrase(&"a".repeat(14)).is_err());
    }

    #[test]
    fn accepts_passphrase_at_maximum_length() {
        assert!(validate_passphrase(&"a".repeat(1024)).is_ok());
        assert!(validate_passphrase(&"a".repeat(1025)).is_err());
    }

    #[test]
    fn maximum_counts_characters_not_bytes() {
        let two_byte_characters = "ż".repeat(1024);
        assert_eq!(two_byte_characters.len(), 2048);
        assert!(validate_passphrase(&two_byte_characters).is_ok());
    }

    #[test]
    fn counts_emoji_as_one_character() {
        let emoji_passphrase = "🔑".repeat(15);
        assert_eq!(emoji_passphrase.len(), 60);
        assert!(validate_passphrase(&emoji_passphrase).is_ok());
        assert!(validate_passphrase(&"🔑".repeat(14)).is_err());
    }

    #[test]
    fn accepts_spaces_and_symbols() {
        assert!(validate_passphrase("correct horse battery staple").is_ok());
        assert!(validate_passphrase("p@ss w0rd! #$%^&*()").is_ok());
    }

    #[test]
    fn rejection_names_the_problem() {
        let error = validate_passphrase("too short").unwrap_err();
        assert_eq!(error.to_string(), "invalid passphrase length");
    }
}
