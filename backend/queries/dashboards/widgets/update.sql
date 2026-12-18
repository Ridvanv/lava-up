UPDATE dashboards.dashboard_widgets
SET kind = $2::dashboards.dashboard_widget_kind, title = $3,
    x = $4, y = $5, width = $6, height = $7, configuration = $8
WHERE id = $1
RETURNING id, dashboard_id, kind AS "kind: WidgetKind", title,
          jsonb_build_object('x', x, 'y', y, 'width', width, 'height', height)
              AS "layout!: Json<WidgetLayout>",
          configuration AS "configuration: Json<WidgetConfig>",
          created_at, updated_at
