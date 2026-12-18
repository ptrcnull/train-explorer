use async_trait::async_trait;
use common::{fragments, settings::Settings};
use web_sys::{Element, window};

use crate::{
    app::AppData,
    error::{Error, WithError as _},
    get_settings, set_title,
    views::View,
};

pub struct SettingsView {
    el: Element,
}

impl SettingsView {
    pub fn new(el: Element) -> Self {
        Self { el }
    }
}

#[async_trait(?Send)]
impl View for SettingsView {
    async fn update(&mut self, data: &AppData) -> Result<(), Error> {
        let settings = Settings::from_form(&data.params);
        let cookies = settings.as_cookies();

        for cookie in cookies {
            let store = window()
                .with_err_msg("could not get window")?
                .cookie_store();

            store.set_with_name_and_value(cookie.0, &cookie.1).await?;
        }

        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        let settings = get_settings().await?;

        let text = fragments::settings::page(&settings);
        set_title(&fragments::settings::title());
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }
}
