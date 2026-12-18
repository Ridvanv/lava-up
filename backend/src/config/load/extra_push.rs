use super::super::PushConfig;
use super::Reader;

pub(super) fn load_push<F: Fn(&str) -> Option<String>>(reader: &mut Reader<F>) -> PushConfig {
    let enabled = reader.parse_or("FCM_ENABLED", false);
    let service_account_file = reader
        .raw("FCM_SERVICE_ACCOUNT_FILE")
        .map(std::path::PathBuf::from);
    let project_id = reader.raw("FCM_PROJECT_ID");
    if enabled {
        let Some(path) = service_account_file.as_ref() else {
            reader
                .errors
                .push("FCM_SERVICE_ACCOUNT_FILE is required when FCM_ENABLED=true".to_owned());
            return PushConfig {
                enabled,
                service_account_file,
                project_id,
            };
        };
        if project_id.as_deref().is_none_or(|v| v.trim().is_empty()) {
            reader
                .errors
                .push("FCM_PROJECT_ID is required when FCM_ENABLED=true".to_owned());
        }
        let raw = match std::fs::read_to_string(path) {
            Ok(v) => v,
            Err(e) => {
                reader.errors.push(format!(
                    "FCM_SERVICE_ACCOUNT_FILE: cannot read {}: {e}",
                    path.display()
                ));
                return PushConfig {
                    enabled,
                    service_account_file,
                    project_id,
                };
            }
        };
        if let Err(e) = crate::integrations::fcm::validate_service_account_json(&raw) {
            reader.errors.push(format!("FCM_SERVICE_ACCOUNT_FILE: {e}"));
        }
    }
    PushConfig {
        enabled,
        service_account_file,
        project_id,
    }
}
