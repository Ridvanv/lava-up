INSERT INTO dashboards.dashboard_widgets
    (dashboard_id, kind, title, x, y, width, height, configuration)
VALUES ($1, $2::dashboards.dashboard_widget_kind, $3, $4, $5, $6, $7, $8)
RETURNING id, dashboard_id, kind AS "kind: WidgetKind", title,
          jsonb_build_object('x', x, 'y', y, 'width', width, 'height', height)
              AS "layout!: Json<WidgetLayout>",
          configuration AS "configuration: Json<WidgetConfig>",
          created_at, updated_at
