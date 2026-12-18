use async_trait::async_trait;
use web_sys::Element;

use crate::{app::AppData, error::Error};

pub mod departures;
pub mod front_page;
pub mod not_found;
pub mod search;
pub mod settings;
pub mod train;

use departures::DeparturesView;
use front_page::FrontPageView;
use not_found::NotFoundView;
use search::SearchView;
use settings::SettingsView;
use train::TrainView;

#[async_trait(?Send)]
pub trait View {
    async fn update(&mut self, data: &AppData) -> Result<(), Error>;
    async fn render(&mut self) -> Result<(), Error>;
    async fn refresh(&mut self) -> Result<(), Error> {
        self.render().await
    }
    fn hydrate(&mut self) -> Result<(), Error> {
        Ok(())
    }
}

pub fn new_view(el: Element, data: &AppData) -> Box<dyn View> {
    match data.view_name.as_str() {
        "" => Box::new(FrontPageView::new(el)),
        "departures" => Box::new(DeparturesView::new(el, data)),
        "search" => Box::new(SearchView::new(el, data)),
        "train" => Box::new(TrainView::new(el, data)),
        "settings" => Box::new(SettingsView::new(el)),
        view_name => Box::new(NotFoundView::new(el, view_name.to_owned())),
    }
}
