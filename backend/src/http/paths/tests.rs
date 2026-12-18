//! Path constants are built from the API prefix.

#[test]
fn paths_are_built_from_the_prefix() {
    assert_eq!(super::auth::LOGIN, "/api/v1/auth/login");
    assert!(super::users::DEACTIVATE.starts_with(super::API_PREFIX));
}
