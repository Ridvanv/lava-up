//! FCM HTTP v1, isolated behind the provider abstraction.

mod auth;
mod provider;
mod service_account;
mod signing;

pub use provider::{FCM_ENDPOINT, FcmProvider, PushMessage, SendOutcome};
pub use service_account::{ServiceAccount, validate_service_account_json};
