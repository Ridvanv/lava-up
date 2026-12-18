//! Links: which schemes are allowed, and the file and task references.

use uuid::Uuid;

use super::{MarkdownError, Parsed};
use crate::tasks::values::parse_task_key;

/// A task named in a body by its key (`WEB-142`): the group's key and the task's number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaskKey {
    pub group_key: String,
    pub number: i32,
}

/// Records a link or image destination, or refuses it.
pub(super) fn check_link(url: &str, parsed: &mut Parsed) -> Result<(), MarkdownError> {
    let Some((scheme, rest)) = url.split_once(':') else {
        return Err(MarkdownError::LinkScheme(String::new()));
    };
    match scheme.to_ascii_lowercase().as_str() {
        "http" | "https" | "mailto" => Ok(()),
        "attachment" => {
            let id = rest
                .parse::<Uuid>()
                .map_err(|_| MarkdownError::BadReference(url.to_owned()))?;
            parsed.attachments.push(id);
            Ok(())
        }
        "task" => {
            let (group_key, number) =
                parse_task_key(rest).ok_or_else(|| MarkdownError::BadReference(url.to_owned()))?;
            parsed.tasks.push(TaskKey {
                group_key: group_key.as_str().to_owned(),
                number,
            });
            Ok(())
        }
        "user" => {
            let id = rest
                .parse::<Uuid>()
                .map_err(|_| MarkdownError::BadReference(url.to_owned()))?;
            parsed.user_mentions.push(id);
            Ok(())
        }
        "page" => {
            let id = rest
                .parse::<Uuid>()
                .map_err(|_| MarkdownError::BadReference(url.to_owned()))?;
            parsed.page_links.push(id);
            Ok(())
        }
        other => Err(MarkdownError::LinkScheme(other.to_owned())),
    }
}
