use maud::{Markup, html};

pub fn page() -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (super::search::header(""))
        }
        article {
            section {
                p {
                    "app for viewing schedules of PKP Intercity trains (and possibly more?)"
                }
                p {
                    "design heavily inspired by "
                    a href="https://bahn.expert/about" { "bahn.expert" }
                    " by "
                    a href="https://chaos.social/@marudor" { "marudor" }
                }
            }
        }
    }
}

pub fn header() -> Markup {
    html! {
        nav-main {
            "trains.ptrc.gay"
        }
    }
}
