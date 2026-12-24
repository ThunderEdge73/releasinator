use dioxus::{prelude::*, router::NavigationTarget::External};
use dioxus_i18n::t;

use crate::screens::{Route, util::{Back, Popup, PopupState, button_style}};

#[component]
pub fn RegisterUser() -> Element {
    let nav = navigator();
    let mut ts_popup_state = use_signal(|| ThunderstoreDialogData::default());
    rsx! {
        div {
            class: "flex flex-col w-screen h-screen place-content-center gap-2",
            div {
                div {
                    button {
                        class: button_style("blue", 200),
                        onclick: move |_| {
                            ts_popup_state.write().toggle_state();
                        },
                        "A"
                    }
                }
            },
            path {
                class: "fill-white",
                d: "M1.22338 42.0963L17.6581 70.6724L25.2453 54.9355L16.946 40.5157C16.0241 38.9193 16.0241 37.0814 16.946 35.4769L27.3036 17.4748C28.2262 15.8721 29.8093 14.9558 31.6513 14.9565H37.2201L26.4428 39.2097H39.7588L21.6529 74.2903L58.0154 30.7244H46.8373L54.4657 14.9565H67.8302H75.6033L83.9218 0.499998H60.1049H44.2595H25.1582C22.1555 0.500702 19.5783 1.99294 18.0751 4.59684L1.22338 33.8963C-0.276226 36.5065 -0.277278 39.4994 1.22338 42.0963ZM26.4154 75.5H58.8642C61.8606 75.5 64.4438 74.0074 65.9511 71.3965L82.8032 42.0956C84.294 39.4994 84.294 36.5065 82.8032 33.8956L76.0642 22.1793H59.4293L67.0799 35.4769C67.9941 37.0828 67.9941 38.9204 67.0775 40.5164L56.7237 58.5227C55.7951 60.1279 54.211 61.0428 52.3669 61.0428H44.8429L39.6151 60.9839L26.4154 75.5Z"
            },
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
            class: "
            flex flex-col items-center h-screen place-content-center
            ",
            div {
                class: "flex flex-col items-center gap-2 bg-b-grey border-4 border-b-lightgrey p-2 rounded-lg",
                div {
                    class: "max-w-[300px]",
                    { t!("ts_instructions") },
                },
                div {
                    class: "
                    flex flex-col items-center place-content-center
                    ",
                    Link {
                        class: "underline text-b-blue",
                        to: External::<Route>("https://thunderstore.io/".to_string()),
                        new_tab: true,
                        { t!("ts_make_acct") },
                    },
                    Link {
                        class: "underline text-b-blue",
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
                div {
                    button {
                        class: "bg-b-filter p-1 hover:bg-b-darkfilter rounded-lg p-2 disabled:bg-b-darkgrey",
                        disabled: !signal.read().is_initialized(),
                        onclick: move |_| {
                            signal.write().toggle_state();
                        },
                        "Continue",
                    }
                },
            }
        }
    }
}
