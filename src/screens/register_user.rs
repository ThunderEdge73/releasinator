use dioxus::{prelude::*, router::NavigationTarget::External};
use dioxus_i18n::t;

use crate::screens::Route;

#[component]
pub fn RegisterUser() -> Element {
    rsx! {}
}

#[component]
pub fn GithubAuth(active: Signal<bool>) -> Element {
    let mut token = use_signal(|| "".to_string());
    let mut code = use_signal(|| "______".to_string());
    rsx! {
        body {
            div {
                div {
                    
                }
            },
            div {
                "{code}",
            },
            div {
                div {
                    
                },
                div {
                    
                },
            },
        }
    }
}

#[component]
pub fn ThunderstoreAuth() -> Element {
    let mut token = use_signal(|| "".to_string());
    let mut name = use_signal(|| "".to_string());
    rsx! {
        body {
            div {
                { t!("ts_instructions") },
            },
            div {
                Link {
                    to: External::<Route>("https://thunderstore.io/".to_string()),
                    { t!("ts_make_acct") },
                },
                Link {
                    to: External::<Route>("https://github.com/thunderstore-io/thunderstore-cli/wiki#Authentication".to_string()),
                    { t!("ts_get_token") },
                },
            },
            div {
                input {
                    type: "text",
                    placeholder: t!("ts_enter_name"),
                    required: true,
                    oninput: move |e| {
                        name.set(e.value());
                    }
                },
            },
            div {
                input {
                    type: "text",
                    placeholder: t!("ts_enter_token"),
                    required: true,
                    oninput: move |e| {
                        token.set(e.value());
                    }
                },
            },
        }
    }
}
