use maud::{Markup, html};

use crate::APP_NAME;

fn commit_link(commit: &str) -> Markup {
    if commit.is_empty() || commit == "unknown" {
        html! {
            (commit)
        }
    } else {
        html! {
            a href={ "https://git.ddd.rip/ptrcnull/pkpic-spotter-rust/commit/" (commit) } {
                (commit)
            }
        }
    }
}

pub fn versions(server_commit: &str, client_commit: Option<&str>) -> Markup {
    let server_ver = html! {
        p {
            "server built from commit: " (commit_link(server_commit))
        }
    };

    if let Some(client_commit) = client_commit {
        if client_commit == server_commit {
            html! {
                p {
                    "app built from commit: " (commit_link(server_commit))
                }
            }
        } else {
            html! {
                (server_ver)
                p {
                    "client built from commit: " (commit_link(client_commit))
                }
            }
        }
    } else {
        server_ver
    }
}

pub fn page(server_commit: &str, client_commit: Option<&str>) -> Markup {
    let versions = versions(server_commit, client_commit);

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
                hr {}
                #versions {
                    (versions)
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

pub fn title() -> String {
    APP_NAME.to_string()
}
