use std::marker::PhantomData;

use async_trait::async_trait;
use common::{
    fragments,
    routes::{
        Route, RouteResult, departures::DeparturesRoute, not_found::NotFoundRoute,
        search::SearchRoute, train::TrainRoute,
    },
};
use web_sys::Element;

use crate::{
    api::ApiClient,
    app::{AppData, redirect},
    error::Error,
    set_title,
};

pub mod front_page;
pub mod settings;

use front_page::FrontPageView;
use settings::SettingsView;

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
        "departures" => Box::new(RoutedView::<DeparturesRoute>::new(el, data)),
        "search" => Box::new(RoutedView::<SearchRoute>::new(el, data)),
        "train" => Box::new(RoutedView::<TrainRoute>::new(el, data)),
        "settings" => Box::new(SettingsView::new(el)),
        _ => Box::new(RoutedView::<NotFoundRoute>::new(el, data)),
    }
}

pub struct RoutedView<R: Route> {
    el: Element,
    data: AppData,

    phantom: PhantomData<R>,
}

impl<R: Route> RoutedView<R> {
    pub fn new(el: Element, data: &AppData) -> Self {
        Self {
            el,
            data: data.clone(),
            phantom: PhantomData,
        }
    }
}

#[async_trait(?Send)]
impl<R: Route> View for RoutedView<R> {
    async fn update(&mut self, data: &AppData) -> Result<(), Error> {
        self.data = data.clone();
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        let route = R::new(&self.data);

        let api = ApiClient::new();

        self.el.class_list().add_1("disabled")?;
        let res = route.render(api).await;
        self.el.class_list().remove_1("disabled")?;

        match res {
            Ok(RouteResult::Redirect(href)) => {
                redirect(href);
            }
            Ok(RouteResult::Page(title, text)) => {
                set_title(&title);
                self.el.set_inner_html(&text.into_string());
            }
            Err(err) => {
                set_title(&fragments::error::title());
                let text = fragments::error::page(&err.to_string());
                self.el.set_inner_html(&text.into_string());
            }
        }

        Ok(())
    }
}
