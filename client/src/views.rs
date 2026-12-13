use crate::{app::AppData, error::Error};

pub mod departures;
pub mod not_found;
pub mod train;

use departures::DeparturesView;
use not_found::NotFoundView;
use train::TrainView;
use web_sys::Element;

pub trait View {
    async fn update(&mut self, data: &AppData) -> Result<(), Error>;
    async fn render(&mut self) -> Result<(), Error>;
}

pub enum ViewImpl {
    Departures(DeparturesView),
    NotFound(NotFoundView),
    Train(TrainView),
}

impl ViewImpl {
    pub fn new(el: Element, data: &AppData) -> Self {
        match data.view_name.as_str() {
            "departures" => Self::Departures(DeparturesView::new(el, data)),
            "train" => Self::Train(TrainView::new(el, data)),
            _ => Self::NotFound(NotFoundView::new(el)),
        }
    }
}

/// this bitch so poor she's handrolling vtables
impl View for ViewImpl {
    async fn update(&mut self, data: &AppData) -> Result<(), Error> {
        match self {
            ViewImpl::Departures(departures_view) => departures_view.update(data).await,
            ViewImpl::NotFound(not_found_view) => not_found_view.update(data).await,
            ViewImpl::Train(train_view) => train_view.update(data).await,
        }
    }

    async fn render(&mut self) -> Result<(), Error> {
        match self {
            ViewImpl::Departures(departures_view) => departures_view.render().await,
            ViewImpl::NotFound(not_found_view) => not_found_view.render().await,
            ViewImpl::Train(train_view) => train_view.render().await,
        }
    }
}
