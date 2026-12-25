use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{AppState, backend::config::User, get_app_state, screens::{Route, util::Back}};

#[component]
pub fn ManageUsers() -> Element {
    let nav = navigator();
    let state = use_context::<AppState>();
    let curr_user = &state.config.read().curr_user;
    let all_users = &state.config.read().users;
    rsx! {
        body {
            div {
                button {
                    onclick: move |_| {
                        nav.push(Route::RegisterUser);
                    },
                    "Add User",
                },
            }
            { Back() }
        },
    }
}


#[component]
pub fn UserInfoBlock(user: User, index: usize) -> Element {
    rsx! {
        div {
            div {
                { user.name },
            },
            div {
                button {
                    onclick: |_| {
                    },
                    "Modify"
                },
                button {
                    onclick: move |_| {
                        get_app_state().write().remove_user(index);
                    },
                    "Delete"
                },
            }
        },
    }
}