use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{AppState, get_app_state, screens::Route};

#[component]
pub fn Home() -> Element {
    let nav = navigator();
    rsx! {
        body {
            div {
                div {
                    div {
                        "Releasinator",
                    },
                    div {
                        button {
                            class: "bg-green-500 p-1 hover:bg-green-600 disabled:bg-gray-500",
                            r#type: "button",
                            disabled: get_app_state().read().curr_user.is_none(),
                            onclick: move |_| {
                                nav.push(Route::ViewMods);
                            },
                            "Release a Mod",
                        },
                    },
                    div {
                        button {
                            class: "bg-orange-500 p-1 hover:bg-orange-600",
                            r#type: "button",
                            onclick: move |_| {
                                nav.push(Route::ManageUsers);
                            },
                            "Manage Users",
                        },
                    },
                }
            },
        }
    }
}