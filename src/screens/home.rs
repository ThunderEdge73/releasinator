use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{get_app_state, screens::Route};

#[component]
pub fn Home() -> Element {
    let nav = navigator();
    rsx! {
        body {
            div {
                "Releasinator",
            }
            div {
                button {
                    disabled: get_app_state().read().curr_user.is_none(),
                    onclick: move |_| {
                        nav.push(Route::ViewMods);
                    },
                    "Release a Mod",
                },
            }
            div {
                button {
                    onclick: move |_| {
                        nav.push(Route::ManageUsers);
                    },
                    "Manage Users",
                },
            }
        },
    }
}