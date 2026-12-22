use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{AppState, backend::config::User, get_app_state};

#[component]
pub fn ManageUsers() -> Element {
    let state = use_context::<AppState>();
    let curr_user = &state.config.read().curr_user;
    let all_users = &state.config.read().users;
    rsx! {
        
    }
}


#[component]
pub fn UserInfoBlock(user: User, index: usize) -> Element {
    rsx! {
        div {
            div {
                div {
                    { user.name },
                },
            },
            div {
                div {
                    button {
                        onclick: |_| {
                        },
                        "Modify"
                    },
                },
                div {
                    button {
                        onclick: move |_| {
                            get_app_state().write().remove_user(index);
                        },
                        "Delete"
                    },
                }
            }
        },
    }
}