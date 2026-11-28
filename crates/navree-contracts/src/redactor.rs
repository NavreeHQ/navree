//! [`Redactor`]: the one list of what counts as a secret, and the masking
//! built on it.
//!
//! Configuration, the logger, Logbook, Lighthouse, Fleet and the audit trail
//! each need to hide credentials from what they print or store. They share
//! this list of name fragments and add their own to it, so a word that is
//! secret in one place is secret in all of them. Where a value is known to be
//! a credential by its type (`Secret<T>`, `#[config(secret)]`), the exact path
//! says so and the name does not matter; a path known to be public stays
//! visible even if its name looks secret.

use std::collections::BTreeSet;

use serde_json::Value;

/// What a masked value is replaced with.
pub const REDACTED: &str = "[redacted]";

/// Finds secrets by name and by path, and masks them.
///
/// ```
/// use navree_contracts::Redactor;
///
/// let redactor = Redactor::new();
/// assert!(redactor.is_secret("Authorization"));
/// assert!(redactor.is_secret("db_password"));
/// assert!(!redactor.is_secret("username"));
///
/// // The type knows better than the name.
/// let redactor = Redactor::new()
///     .with_fragments(["key"])
///     .with_secret_paths(["billing.signing"])
///     .with_public_paths(["realtime.key"]);
/// assert!(redactor.is_secret_path("billing.signing"));
/// assert!(!redactor.is_secret_path("realtime.key"));
/// assert!(redactor.is_secret_path("app.key"));
/// ```
#[derive(Clone, Debug)]
pub struct Redactor {
    fragments: Vec<String>,
    secret_paths: BTreeSet<String>,
    public_paths: BTreeSet<String>,
}

impl Redactor {
    /// What masked values are replaced with.
    pub const REDACTED: &'static str = REDACTED;

    /// The fragments every redactor starts with: a name that contains one
    /// of them (in any case) holds a secret. `api-key` is the header form
    /// (`X-Api-Key`).
    pub const DEFAULT_FRAGMENTS: [&'static str; 15] = [
        "password",
        "passwd",
        "pwd",
        "passphrase",
        "secret",
        "token",
        "authorization",
        "cookie",
        "credential",
        "dsn",
        "api_key",
        "api-key",
        "apikey",
        "private_key",
        "connection_string",
    ];

    /// A redactor with [`DEFAULT_FRAGMENTS`](Redactor::DEFAULT_FRAGMENTS).
    pub fn new() -> Self {
        Self::from_fragments(Self::DEFAULT_FRAGMENTS)
    }

    /// A redactor with these fragments only (matched in any case; blank
    /// ones are dropped). Use it where an app configures the list, such as
    /// `log.redact`.
    pub fn from_fragments<I, S>(fragments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Redactor {
            fragments: normalize(fragments),
            secret_paths: BTreeSet::new(),
            public_paths: BTreeSet::new(),
        }
    }

    /// Adds fragments to the list.
    #[must_use]
    pub fn with_fragments<I, S>(mut self, extra: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        for fragment in normalize(extra) {
            if !self.fragments.contains(&fragment) {
                self.fragments.push(fragment);
            }
        }
        self
    }

    /// Names paths (`mail.api_key`) that are secrets whatever their names.
    #[must_use]
    pub fn with_secret_paths<I, S>(mut self, paths: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.secret_paths
            .extend(paths.into_iter().map(|path| path.as_ref().to_owned()));
        self
    }

    /// Names paths (`realtime.key`) that are public whatever their names.
    #[must_use]
    pub fn with_public_paths<I, S>(mut self, paths: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        self.public_paths
            .extend(paths.into_iter().map(|path| path.as_ref().to_owned()));
        self
    }

    /// The fragments, lower-cased.
    pub fn fragments(&self) -> &[String] {
        &self.fragments
    }

    /// Whether a value named `name` (a key, a header, a field) is a secret
    /// by its name: it contains a fragment, in any case, and its last word
    /// does not say that it only names or dates a secret. `api_key_id`,
    /// `token_expires_at`, `password_changed_at`, `secret_rotated_at` and
    /// `token_count` hold an identifier, a time or a number, never the
    /// credential, so an audit entry can say which key did something: a
    /// name that ends in `id`, `ids`, `at`, `count`, `kind`, `type` or
    /// `name` after the fragment is public. A name that ends in anything
    /// else (`password_hash`, `api_key_value`, `session_token`) is masked,
    /// and so is a name whose last word is the fragment itself. A name whose
    /// last word is `id` or `ids` and whose word before it is `secret`
    /// (`secret_id`, `client_secret_id`) is masked too: it is ambiguous, the
    /// credential of an AppRole sign-in in HashiCorp Vault and elsewhere the
    /// name of a secret's identifier, and an ambiguous name fails closed.
    pub fn is_secret(&self, name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        let holds = |text: &str| {
            self.fragments
                .iter()
                .any(|fragment| text.contains(fragment.as_str()))
        };
        if !holds(&lower) {
            return false;
        }
        let tail = last_word(name);
        if !NOT_THE_VALUE.contains(&tail.to_ascii_lowercase().as_str()) {
            return true;
        }
        // An `id` that follows `secret` stays masked: it may be the credential itself.
        let before = &name[..name.len() - tail.len()];
        if ["id", "ids"].contains(&tail.to_ascii_lowercase().as_str())
            && last_word(before).eq_ignore_ascii_case("secret")
        {
            return true;
        }
        // The last word frees the name only when a fragment stands before it.
        !holds(&lower[..lower.len() - tail.len()])
    }

    /// Whether the value at the dotted `path` is a secret: a path named as a
    /// secret is, a path named as public is not, and any other is judged by
    /// its name.
    pub fn is_secret_path(&self, path: &str) -> bool {
        if self.secret_paths.contains(path) {
            return true;
        }
        if self.public_paths.contains(path) {
            return false;
        }
        self.is_secret(path)
    }

    /// Replaces, at any depth, the value of every object member whose key
    /// is a secret by name.
    pub fn mask_json(&self, value: &mut Value) {
        match value {
            Value::Object(map) => {
                for (key, member) in map.iter_mut() {
                    if self.is_secret(key) {
                        *member = Value::String(REDACTED.to_owned());
                    } else {
                        self.mask_json(member);
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|item| self.mask_json(item)),
            _ => {}
        }
    }
}

impl Default for Redactor {
    fn default() -> Self {
        Self::new()
    }
}

/// The last words that say a name identifies or dates a secret and holds none: `api_key_id`,
/// `token_expires_at`, `token_count`.
const NOT_THE_VALUE: [&str; 7] = ["id", "ids", "at", "count", "kind", "type", "name"];

/// The last word of `name`, split at `_`, `-`, `.`, a space or a slash, and inside a word where
/// a capital follows a small letter or a digit (`apiKeyId` ends in `Id`). A trailing
/// separator is left out.
fn last_word(name: &str) -> &str {
    let name = name.trim_end_matches(['_', '-', '.', ' ', '/']);
    let word = name
        .rsplit(['_', '-', '.', ' ', '/'])
        .next()
        .unwrap_or(name);
    let mut start = 0;
    let mut previous: Option<char> = None;
    for (at, c) in word.char_indices() {
        if c.is_ascii_uppercase()
            && previous.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit())
        {
            start = at;
        }
        previous = Some(c);
    }
    &word[start..]
}

/// Lower-cased, trimmed, without blanks and repeats.
fn normalize<I, S>(fragments: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut out: Vec<String> = Vec::new();
    for fragment in fragments {
        let fragment = fragment.as_ref().trim().to_ascii_lowercase();
        if !fragment.is_empty() && !out.contains(&fragment) {
            out.push(fragment);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_default_list_finds_credentials_by_name_in_any_case() {
        let redactor = Redactor::new();
        for name in [
            "password",
            "DB_PASSWORD",
            "X-Api-Key",
            "apiKey",
            "Authorization",
            "Set-Cookie",
            "client_secret",
            "access_token",
            "sentry_dsn",
            "private_key",
            "connection_string",
        ] {
            assert!(redactor.is_secret(name), "{name}");
        }
        for name in ["username", "monkey", "keyword", "title", "key"] {
            assert!(!redactor.is_secret(name), "{name}");
        }
    }

    /// A name that identifies or dates a secret holds none, so an audit entry can say which key
    /// did something; everything else that names one is masked.
    #[test]
    fn a_name_that_identifies_or_dates_a_secret_is_not_one() {
        let redactor = Redactor::new();
        for name in [
            "api_key_id",
            "apiKeyId",
            "API_KEY_ID",
            "x-api-key-id",
            "token_expires_at",
            "tokenExpiresAt",
            "password_changed_at",
            "secret_rotated_at",
            "token_count",
            "api_key_ids",
            "token_kind",
            "token_type",
            "secret_name",
            "session.token_id",
            "secret_key_id",
        ] {
            assert!(!redactor.is_secret(name), "{name} is not a secret");
        }
        for name in [
            "password_hash",
            "api_key",
            "x-api-key",
            "X-Api-Key",
            "api_key_value",
            "client_secret",
            "secret_key_base",
            "session_token",
            "authorization",
            "token",
            "password",
            "access_token",
            "token_id_hash",
            "password_at_rest",
            "apiKey",
            "tokenid",
            // In HashiCorp Vault's AppRole sign-in `secret_id` is the credential itself, and
            // elsewhere the name of a secret's identifier: ambiguous, so a name whose word before
            // `id` or `ids` is `secret` is masked.
            "secret_id",
            "secretId",
            "SECRET_ID",
            "x-secret-id",
            "secret_ids",
            "client_secret_id",
            "approle.secret_id",
        ] {
            assert!(redactor.is_secret(name), "{name} is a secret");
        }
    }

    #[test]
    fn a_path_marked_secret_stays_secret_whatever_its_name() {
        let redactor =
            Redactor::new().with_secret_paths(["billing.signing_key_id", "mail.token_count"]);
        assert!(redactor.is_secret_path("billing.signing_key_id"));
        assert!(redactor.is_secret_path("mail.token_count"));
        assert!(!redactor.is_secret_path("billing.api_key_id"));
        // A path marked public is public whatever its name, as before.
        let redactor = Redactor::new().with_public_paths(["realtime.api_key"]);
        assert!(!redactor.is_secret_path("realtime.api_key"));
    }

    #[test]
    fn a_json_member_that_names_a_key_is_kept_and_the_key_itself_is_masked() {
        let mut value = json!({
            "api_key_id": "key_01",
            "api_key": "sk_live_x",
            "token_expires_at": "2026-12-01T00:00:00Z",
            "token": "t",
            "password_changed_at": 1_790_000_000,
            "password_hash": "$argon2id$..",
        });
        Redactor::new().mask_json(&mut value);
        assert_eq!(
            value,
            json!({
                "api_key_id": "key_01",
                "api_key": "[redacted]",
                "token_expires_at": "2026-12-01T00:00:00Z",
                "token": "[redacted]",
                "password_changed_at": 1_790_000_000,
                "password_hash": "[redacted]",
            })
        );
    }

    #[test]
    fn fragments_are_cleaned_and_extended_without_repeats() {
        let redactor = Redactor::from_fragments([" Secret ", "", "secret", "PIN"]);
        assert_eq!(redactor.fragments(), ["secret", "pin"]);
        let redactor = redactor.with_fragments(["pin", "otp"]);
        assert_eq!(redactor.fragments(), ["secret", "pin", "otp"]);
        assert!(redactor.is_secret("user_pin"));
        assert!(!redactor.is_secret("password"));
    }

    #[test]
    fn a_path_is_judged_by_type_knowledge_before_its_name() {
        let redactor = Redactor::new()
            .with_fragments(["key"])
            .with_secret_paths(["billing.signing"])
            .with_public_paths(["realtime.key"]);
        assert!(redactor.is_secret_path("billing.signing"));
        assert!(!redactor.is_secret_path("realtime.key"));
        assert!(redactor.is_secret_path("app.key"));
        assert!(redactor.is_secret_path("mail.smtp_password"));
        assert!(!redactor.is_secret_path("mail.from"));
    }

    #[test]
    fn json_members_are_masked_at_any_depth() {
        let mut value = json!({
            "user": "asha",
            "password": "hunter2",
            "nested": { "api_key": "k", "list": [{ "token": "t", "ok": 1 }] },
        });
        Redactor::new().mask_json(&mut value);
        assert_eq!(
            value,
            json!({
                "user": "asha",
                "password": "[redacted]",
                "nested": { "api_key": "[redacted]", "list": [{ "token": "[redacted]", "ok": 1 }] },
            })
        );
    }
}
