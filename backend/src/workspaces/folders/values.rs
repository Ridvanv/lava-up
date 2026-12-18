//! Workspace folder value objects.

use crate::validation::single_line_text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderName(String);

impl FolderName {
    pub fn parse(raw: &str) -> Result<Self, String> {
        single_line_text(raw, 100).map(Self)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
