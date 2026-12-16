pub mod home;

use dioxus::router::Routable;
use dioxus::prelude::*;
use home::*;

#[derive(Debug, Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Home,
}