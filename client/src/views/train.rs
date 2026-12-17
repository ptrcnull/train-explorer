use async_trait::async_trait;
use common::{fragments, types::train::DetailedTrain};
use web_sys::Element;

use crate::app::AppData;
use crate::get_current_date;
use crate::{api::ApiClient, error::Error, get_data, set_title, views::View};

pub struct TrainView {
    el: Element,
    id: String,
    date: Option<String>,

    train: Option<DetailedTrain>,
}

impl TrainView {
    pub fn new(el: Element, data: &AppData) -> Self {
        let mut view = Self {
            el,
            id: String::new(),
            date: None,
            train: None,
        };
        view.update_params(data);
        view
    }

    fn update_params(&mut self, data: &AppData) {
        let (id, date) = if let Ok(Some(mut data)) = get_data(&self.el)
            && let Some(id) = data.remove("train-id")
            && false
        {
            (id, None)
        } else {
            let mut args = data.args.iter().cloned();
            let first = args.next().unwrap_or_default();
            let second = args.next();

            if first.contains('-') && first.len() == 10 {
                (second.unwrap_or_default(), Some(first))
            } else {
                (first, second)
            }
        };

        self.id = id;
        self.date = date;
    }

    fn should_refresh(&self) -> bool {
        let Some(train) = &self.train else {
            return true;
        };

        if let Some(date) = &self.date
            && !train.id.starts_with(date)
        {
            return true;
        }

        let equal = self.id == train.comm || self.id == train.number || self.id == train.id;

        !equal
    }

    async fn fetch_train(&self) -> Result<DetailedTrain, Error> {
        let api = ApiClient::new();

        if let Some(date) = &self.date {
            api.train(date, &self.id).await
        } else if !self.id.contains('-') {
            let js_date = get_current_date();
            api.train(&js_date[0..10], &self.id).await
        } else {
            api.train_by_id(&self.id).await
        }
    }
}

#[async_trait(?Send)]
impl View for TrainView {
    async fn update(&mut self, data: &AppData) -> Result<(), Error> {
        crate::console::log(&format!("update with data: {data:?}"));

        self.update_params(data);

        if self.should_refresh() || data.params.get("refresh").is_some_and(|v| v == "true") {
            return self.refresh().await;
        }

        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        if let Some(train) = &self.train {
            let text = fragments::train::page(train);
            self.el.set_inner_html(&text.into_string());
            return Ok(());
        }

        if self.id.is_empty() {
            let text = fragments::train::page_search();
            self.el.set_inner_html(&text.into_string());
            return Ok(());
        }

        self.el.class_list().add_1("disabled")?;

        let train = match self.fetch_train().await {
            Ok(train) => train,
            Err(err) => {
                self.el.class_list().remove_1("disabled")?;
                let text = fragments::train::page_error(&self.id, &err.to_string());
                self.el.set_inner_html(&text.into_string());
                return Ok(());
            }
        };

        set_title(&format!("{} – trains.ptrc.gay", train.comm));

        let text = fragments::train::page(&train);

        self.train.replace(train);

        self.el.class_list().remove_1("disabled")?;
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }

    async fn refresh(&mut self) -> Result<(), Error> {
        self.train = None;

        self.render().await
    }
}
