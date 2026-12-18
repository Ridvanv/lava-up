//! Every widget kind reads persisted rows through the reporting rules.

mod assertions;
mod prepare;

use sqlx::PgPool;

use crate::common::dashboards;

use super::super::setup;

#[sqlx::test]
async fn every_widget_kind_recomputes_from_persisted_data(db: PgPool) {
    let (_app, admin, fixture) = setup::new(db).await;
    let dashboard = dashboards::create(
        &admin,
        &fixture.board.workspace,
        "Every widget",
        "private",
        None,
    )
    .await;
    let ids = prepare::all(&admin, &dashboard, &fixture).await;
    prepare::check_single(&admin, &ids).await;

    let response = admin.get(&dashboards::data(&dashboard)).await;
    response.assert_status(200);
    assert_eq!(response.body["dashboard_id"], dashboard);
    assert_eq!(response.body["widgets"].as_array().unwrap().len(), 10);
    assertions::all(&response.body, &fixture, &ids);
}
