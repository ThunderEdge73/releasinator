use dioxus::{prelude::*, router::NavigationTarget::External};
use dioxus_i18n::t;

use crate::screens::{Route, util::{Back, Popup, PopupState}};

#[component]
pub fn RegisterUser() -> Element {
    let mut ts_popup_state = use_signal(|| ThunderstoreDialogData::default());
    rsx! {
        body {
            button {
                onclick: move |_| {
                    ts_popup_state.write().toggle_state();
                },
                { t!("ts_auth") }
            }
            { Back() },
        }
        Popup<ThunderstoreDialogData> {
            children: rsx! {
                ThunderstoreAuth {
                    signal: ts_popup_state,
                }
            },
            active_state: ts_popup_state,
        },
    }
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

#[derive(Debug, Default, Clone)]
pub struct ThunderstoreDialogData {
    active: bool,
    name: String,
    token: String,
}

impl PopupState for ThunderstoreDialogData {
    fn is_active(&self) -> bool {
        self.active
    }
    fn toggle_state(&mut self) {
        self.active = !self.active;
    }
}

impl ThunderstoreDialogData {
    fn set_name(&mut self, name: String) {
        self.name = name;
    }
    fn set_token(&mut self, token: String) {
        self.token = token;
    }
    fn is_initialized(&self) -> bool {
        !self.name.is_empty() && !self.token.is_empty()
    }
}

#[component]
pub fn ThunderstoreAuth(mut signal: Signal<ThunderstoreDialogData>) -> Element {
    rsx! {
        div {
            div {
                { t!("ts_instructions") },
            },
            div {
                Link {
                    to: External::<Route>("https://thunderstore.io/".to_string()),
                    new_tab: true,
                    { t!("ts_make_acct") },
                },
            },
            div {
                Link {
                    to: External::<Route>("https://github.com/thunderstore-io/thunderstore-cli/wiki#Authentication".to_string()),
                    new_tab: true,
                    { t!("ts_get_token") },
                },
            },
            div {
                input {
                    type: "text",
                    placeholder: t!("ts_enter_name"),
                    required: true,
                    oninput: move |e| {
                        signal.write().set_name(e.value());
                    }
                },
                input {
                    type: "text",
                    placeholder: t!("ts_enter_token"),
                    required: true,
                    oninput: move |e| {
                        signal.write().set_token(e.value());
                    }
                },
            },
            button {
                disabled: !signal.read().is_initialized(),
                onclick: move |_| {
                    signal.write().toggle_state();
                },
                "Continue",
            }
        }
    }
}
