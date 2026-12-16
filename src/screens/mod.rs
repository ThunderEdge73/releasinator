pub mod home;

use dioxus::router::Routable;
use dioxus::prelude::*;
use home::*;

/*
Defines the possible routes of the app.
*/
#[derive(Debug, Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Home,
}