//! Dashboard operations and payloads are present in the OpenAPI document.

use sqlx::PgPool;

use crate::common::TestApp;

#[sqlx::test]
async fn openapi_documents_every_dashboard_operation(db: PgPool) {
    let spec = TestApp::new(db).client().get("/api/v1/openapi.json").await;
    spec.assert_status(200);
    for (path, method) in [
        ("/api/v1/workspaces/{id}/dashboards", "get"),
        ("/api/v1/workspaces/{id}/dashboards", "post"),
        ("/api/v1/dashboards/{id}", "get"),
        ("/api/v1/dashboards/{id}", "patch"),
        ("/api/v1/dashboards/{id}", "delete"),
        ("/api/v1/dashboards/{id}/archive", "post"),
        ("/api/v1/dashboards/{id}/restore", "post"),
        ("/api/v1/dashboards/{id}/widgets", "post"),
        ("/api/v1/widgets/{id}", "patch"),
        ("/api/v1/widgets/{id}", "delete"),
        ("/api/v1/dashboards/{id}/layout", "put"),
        ("/api/v1/dashboards/{id}/data", "get"),
        ("/api/v1/widgets/{id}/data", "get"),
    ] {
        let operation = &spec.body["paths"][path][method];
        assert_eq!(operation["tags"][0], "dashboards", "{method} {path}");
        assert!(
            operation["responses"]["200"].is_object() || operation["responses"]["204"].is_object(),
            "{method} {path}"
        );
    }
    for schema in [
        "CreateDashboardRequest",
        "DashboardDetailResponse",
        "WidgetResponse",
        "CreateWidgetRequest",
        "LayoutRequest",
        "DashboardDataResponse",
        "WidgetDataResponse",
    ] {
        assert!(
            spec.body["components"]["schemas"][schema].is_object(),
            "missing schema {schema}"
        );
    }
}
