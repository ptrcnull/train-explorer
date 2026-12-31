use maud::{Markup, html};

use crate::{APP_NAME, GIT_REPO, GITHUB_MIRROR, types::meta::VersionInfo};

pub fn app_version(ver: Option<&VersionInfo>) -> Markup {
    html! {
        "app version: "
        @if let Some(ver) = ver {
            (ver.display())
        } @else {
            "loading..."
        }
    }
}

pub fn versions(server: &VersionInfo, client: Option<&VersionInfo>) -> Markup {
    html! {
        p {
            "server version: " (server.display())
        }
        p #app-version {
            (app_version(client))
        }
    }
}

pub fn page(server: &VersionInfo, client: Option<&VersionInfo>) -> Markup {
    let versions = versions(server, client);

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
                p {
                    "made by "
                    a href="https://ptrcnull.me" { "ptrcnull" }
                    "."
                }
                p {
                    "bug reports, suggestions, or contributions can be submitted on the GitHub mirror repo: "
                    a href={ (GITHUB_MIRROR) "/issues" } { (GITHUB_MIRROR) "/issues" }
                }
                p {
                    "source code: "
                    a href=(GIT_REPO) { (GIT_REPO) }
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
            (APP_NAME)
        }
    }
}

pub fn title() -> String {
    APP_NAME.to_string()
}
