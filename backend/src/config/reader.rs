//! Reads raw environment values and collects every problem instead of stopping at the first.

use std::{fmt, str::FromStr};

/// Collects every configuration problem instead of stopping at the first one.
pub(super) struct Reader<F> {
    lookup: F,
    pub(super) errors: Vec<String>,
}

impl<F: Fn(&str) -> Option<String>> Reader<F> {
    pub(super) fn new(lookup: F) -> Self {
        Self {
            lookup,
            errors: Vec::new(),
        }
    }

    /// Returns the trimmed value, treating empty strings as unset.
    pub(super) fn raw(&self, key: &str) -> Option<String> {
        (self.lookup)(key)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    }

    pub(super) fn parse_or<T>(&mut self, key: &str, default: T) -> T
    where
        T: FromStr,
        T::Err: fmt::Display,
    {
        match self.raw(key) {
            None => default,
            Some(raw) => raw.parse().unwrap_or_else(|parse_error| {
                self.errors
                    .push(format!("{key}: invalid value '{raw}' ({parse_error})"));
                default
            }),
        }
    }

    /// A value that must be set in production and falls back to `dev_default` otherwise.
    pub(super) fn required_in_production(
        &mut self,
        key: &str,
        production: bool,
        dev_default: &str,
    ) -> String {
        match self.raw(key) {
            Some(value) => value,
            None if production => {
                self.errors.push(format!("{key} is required in production"));
                String::new()
            }
            None => dev_default.into(),
        }
    }

    pub(super) fn check(&mut self, condition_holds: bool, message: &str) {
        if !condition_holds {
            self.errors.push(message.into());
        }
    }
}
