use std::error::Error;

use crate::{
    app::App,
    fragments,
    routes::{Route, RouteResult},
    settings::Settings,
};

#[derive(Default)]
pub struct SettingsRoute {
    new_settings: Option<Settings>,
}

impl Route for SettingsRoute {
    fn new(params: &impl super::RouteInput) -> Self {
        Self {
            new_settings: if let Some(data) = params.get_data() {
                Some(Settings::from_form(&data))
            } else {
                None
            },
        }
    }

    async fn render<E: Error>(&self, app: &impl App<E>) -> Result<RouteResult, E> {
        let current = app.get_settings().await?;

        let settings = if let Some(settings) = &self.new_settings {
            app.set_settings(settings).await?;
            settings
        } else {
            &current
        };

        let title = fragments::settings::title();
        let body = fragments::settings::page(settings);

        Ok(RouteResult::Page(title, body))
    }
}
