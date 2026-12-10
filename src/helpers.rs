use sha2::{Digest, Sha256};
use std::fmt::Write;

const TRANSLATION_PREFIX: &str = "__i18n_";

/// Turns `translation_key` into a variable name by prefixing its SHA256 hash.
pub fn generate_variable_name(translation_key: &str) -> String {
    let hash = Sha256::digest(translation_key);
    let mut variable_name = String::with_capacity(TRANSLATION_PREFIX.len() + hash.len() * 2);
    variable_name.push_str(TRANSLATION_PREFIX);
    for byte in hash {
        write!(variable_name, "{byte:02x}").expect("writing to a String cannot fail");
    }
    variable_name
}

/// Strips the prefix from the variable name so only the hash remains.
pub fn strip_prefix(variable_name: &str) -> &str {
    &variable_name[TRANSLATION_PREFIX.len()..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_variable_name1() {
        let variable_name = generate_variable_name("Hello World!!");
        assert_eq!(
            "__i18n_096c0a72c31f9a2d65126d8e8a401a2ab2f2e21d0a282a6ffe6642bbef65ffd9",
            variable_name
        );
    }

    #[test]
    fn generate_variable_name2() {
        let variable_name = generate_variable_name("Hello World??");
        assert_eq!(
            "__i18n_b357e65520993c7fdce6b04ccf237a3f88a0f77dbfdca784f5d646b5b59e498c",
            variable_name
        );
    }
}
