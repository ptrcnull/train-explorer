use maud::{Markup, html};

pub fn header(search: &str) -> Markup {
    html! {
        nav-main {
            form action="/departures" {
                input type="text" name="stop" placeholder="Search stations/stops..." value=(search);
            }
        }
    }
}
