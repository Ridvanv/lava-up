SELECT id, dashboard_id, kind AS "kind: WidgetKind", title,
       jsonb_build_object('x', x, 'y', y, 'width', width, 'height', height)
           AS "layout!: Json<WidgetLayout>",
       configuration AS "configuration: Json<WidgetConfig>",
       created_at, updated_at
FROM dashboards.dashboard_widgets
WHERE dashboard_id = $1
ORDER BY y, x, id
