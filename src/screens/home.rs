use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{get_app_state, screens::Route, util::button_style};

#[component]
pub fn Home() -> Element {
    let nav = navigator();
    rsx! {
        div {
            class: "flex flex-col w-screen h-screen place-content-center gap-2",
            div {
                "Releasinator",
            },
            div {
                button {
                    class: button_style("green", 200),
                    disabled: get_app_state().read().curr_user.is_none(),
                    onclick: move |_| {
                        nav.push(Route::ViewMods);
                    },
                    "Release a Mod",
                },
            },
            div {
                button {
                    class: button_style("filter", 200),
                    onclick: move |_| {
                        nav.push(Route::ManageUsers);
                    },
                    "Manage Users",
                },
            },
        },
    }
}