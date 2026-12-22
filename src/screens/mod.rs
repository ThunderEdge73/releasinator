pub mod util;
pub mod home;
pub mod view_mods;
pub mod manage_users;
pub mod register_mod;
pub mod register_user;

use dioxus::router::Routable;
use dioxus::prelude::*;
use home::*;
use manage_users::*;
use view_mods::*;
use register_mod::*;
use register_user::*;

/// Defines the possible routes of the app.
#[derive(Debug, Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    Home,
    #[route("/users")]
    ManageUsers,
    #[route("/mods")]
    ViewMods,
    #[route("/register_mod")]
    RegisterMod,
    #[route("/register_user")]
    RegisterUser,
}