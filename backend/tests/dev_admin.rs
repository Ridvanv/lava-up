//! The development admin created at startup for API tools such as Postman.

mod common;

use common::TestApp;
use lava_up::config::DevAdmin;
use sqlx::PgPool;

#[sqlx::test]
async fn the_dev_admin_is_created_once_and_can_log_in(db: PgPool) {
    let app = TestApp::new(db);
    let admin = DevAdmin {
        email: "admin@lavaup.local".into(),
        password: "development admin password".into(),
    };

    assert!(app.state.auth.ensure_dev_admin(&admin).await.unwrap());
    assert!(
        !app.state.auth.ensure_dev_admin(&admin).await.unwrap(),
        "existing account is left alone"
    );

    let client = app.client();
    let login = client
        .login("admin@lavaup.local", "development admin password")
        .await;
    login.assert_status(200);
    assert_eq!(login.body["user"]["role"], "admin");
    assert_eq!(login.body["user"]["status"], "active");

    let user_id = login.body["user"]["id"].as_str().unwrap().parse().unwrap();
    assert_eq!(app.audit_actions(user_id).await, vec!["user_activated"]);
}
