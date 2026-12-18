//! Dashboard request bodies. They validate syntax and shape; workspace id and
//! access checks stay in the service.

use serde::Deserialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dashboards::{
        config::{WidgetConfig, parse_config},
        model::{DashboardVisibility, LayoutItem, WidgetKind, WidgetLayout},
    },
    error::AppResult,
    http::extract::present,
    validation::{Validator, single_line_text},
};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDashboardRequest {
    pub name: String,
    pub visibility: DashboardVisibility,
    pub group_id: Option<Uuid>,
}

impl CreateDashboardRequest {
    pub fn into_command(self) -> AppResult<NewDashboard> {
        let mut validator = Validator::default();
        let name = validator.check("name", single_line_text(&self.name, 100));
        let Some(name) = name else {
            return Err(validator.into_error());
        };
        Ok(NewDashboard {
            name,
            visibility: self.visibility,
            group_id: self.group_id,
        })
    }
}

#[derive(Debug, Clone)]
pub struct NewDashboard {
    pub name: String,
    pub visibility: DashboardVisibility,
    pub group_id: Option<Uuid>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PatchDashboardRequest {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<DashboardVisibility>)]
    pub visibility: Option<Option<DashboardVisibility>>,
    #[serde(default, deserialize_with = "present")]
    #[schema(value_type = Option<Uuid>)]
    pub group_id: Option<Option<Uuid>>,
}

#[derive(Debug, Default)]
pub struct PatchDashboard {
    pub name: Option<String>,
    pub visibility: Option<DashboardVisibility>,
    pub group_id: Option<Option<Uuid>>,
}

impl PatchDashboardRequest {
    pub fn into_command(self) -> AppResult<PatchDashboard> {
        let mut validator = Validator::default();
        let name = self
            .name
            .as_deref()
            .and_then(|raw| validator.check("name", single_line_text(raw, 100)));
        if self.name.is_some() && name.is_none() {
            return Err(validator.into_error());
        }
        Ok(PatchDashboard {
            name,
            visibility: self.visibility.flatten(),
            group_id: self.group_id,
        })
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateWidgetRequest {
    pub kind: WidgetKind,
    pub title: String,
    pub layout: WidgetLayout,
    #[schema(value_type = Object)]
    pub configuration: Value,
}

impl CreateWidgetRequest {
    pub fn into_command(self) -> AppResult<NewWidget> {
        let mut validator = Validator::default();
        let title = validator.check("title", single_line_text(&self.title, 100));
        let layout = check_layout(&mut validator, &self.layout);
        let (Some(title), Some(layout)) = (title, layout) else {
            return Err(validator.into_error());
        };
        let configuration = parse_config(self.kind, &self.configuration)?;
        Ok(NewWidget {
            kind: self.kind,
            title,
            layout,
            configuration,
        })
    }
}

#[derive(Debug, Clone)]
pub struct NewWidget {
    pub kind: WidgetKind,
    pub title: String,
    pub layout: WidgetLayout,
    pub configuration: WidgetConfig,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PatchWidgetRequest {
    pub kind: Option<WidgetKind>,
    pub title: Option<String>,
    pub layout: Option<WidgetLayout>,
    #[schema(value_type = Object)]
    pub configuration: Option<Value>,
}

#[derive(Debug, Default)]
pub struct PatchWidget {
    pub kind: Option<WidgetKind>,
    pub title: Option<String>,
    pub layout: Option<WidgetLayout>,
    pub configuration: Option<Value>,
}

impl PatchWidgetRequest {
    pub fn into_command(self) -> AppResult<PatchWidget> {
        let mut validator = Validator::default();
        let title = self
            .title
            .as_deref()
            .map(|raw| validator.check("title", single_line_text(raw, 100)));
        let layout = self
            .layout
            .as_ref()
            .and_then(|value| check_layout(&mut validator, value));
        if (self.title.is_some() && title.is_none()) || (self.layout.is_some() && layout.is_none())
        {
            return Err(validator.into_error());
        }
        Ok(PatchWidget {
            kind: self.kind,
            title: title.flatten(),
            layout,
            configuration: self.configuration,
        })
    }
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LayoutRequest {
    pub widgets: Vec<LayoutItem>,
}

fn check_layout(validator: &mut Validator, layout: &WidgetLayout) -> Option<WidgetLayout> {
    let valid = (0..=11).contains(&layout.x)
        && (0..=199).contains(&layout.y)
        && layout.width >= 1
        && layout.width <= 12 - layout.x
        && (1..=20).contains(&layout.height);
    validator.check(
        "layout",
        if valid {
            Ok(*layout)
        } else {
            Err(
                "must fit the 12-column grid (x 0-11, y 0-199, width within the grid, height 1-20)"
                    .into(),
            )
        },
    )
}
