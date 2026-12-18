//! Two-factor authentication building blocks: TOTP codes (RFC 6238), encryption
//! of TOTP secrets at rest, and recovery codes. No database or HTTP here; the
//! auth service combines these with the repository.

mod cipher;
mod recovery;
mod totp;

pub use cipher::SecretCipher;
pub use recovery::{
    RECOVERY_CODE_COUNT, RecoveryCode, generate_recovery_codes, hash_recovery_code,
};
pub use totp::{Enrollment, TotpSecret, enrollment, verify_code};
