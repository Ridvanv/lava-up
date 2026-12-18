use serde_json::{Value, json};

use super::Client;

pub const LINKS: &str = "/api/v1/shares/links";
pub const GRANTS: &str = "/api/v1/shares/grants";
pub const GRANT_VIEW: &str = "/api/v1/shares/grants/view";
pub const PUBLIC_VIEW: &str = "/api/v1/shares/public/view";

pub fn collection(resource_type: &str, resource_id: &str) -> String {
    format!("/api/v1/shares?resource_type={resource_type}&resource_id={resource_id}")
}

pub fn item(id: &str) -> String {
    format!("/api/v1/shares/{id}")
}

pub async fn create_link(client: &Client, resource_type: &str, resource_id: &str) -> Value {
    let response = client
        .post(
            LINKS,
            json!({ "resource_type": resource_type, "resource_id": resource_id }),
        )
        .await;
    response.assert_status(201);
    response.body
}

pub async fn create_link_expiring(
    client: &Client,
    resource_type: &str,
    resource_id: &str,
    expires_at: &str,
) -> Value {
    let response = client
        .post(
            LINKS,
            json!({
                "resource_type": resource_type,
                "resource_id": resource_id,
                "expires_at": expires_at,
            }),
        )
        .await;
    response.assert_status(201);
    response.body
}

pub async fn create_grant(
    client: &Client,
    resource_type: &str,
    resource_id: &str,
    email: &str,
) -> Value {
    let response = client
        .post(
            GRANTS,
            json!({
                "resource_type": resource_type,
                "resource_id": resource_id,
                "grantee_email": email,
            }),
        )
        .await;
    response.assert_status(201);
    response.body
}

pub async fn view_public(
    client: &Client,
    token: &str,
    resource_type: &str,
    resource_id: &str,
) -> super::client::TestResponse {
    client
        .post(
            PUBLIC_VIEW,
            json!({
                "token": token,
                "resource_type": resource_type,
                "resource_id": resource_id,
            }),
        )
        .await
}

pub async fn view_granted(
    client: &Client,
    resource_type: &str,
    resource_id: &str,
) -> super::client::TestResponse {
    client
        .post(
            GRANT_VIEW,
            json!({ "resource_type": resource_type, "resource_id": resource_id }),
        )
        .await
}
