use dioxus::prelude::*;
use dioxus_i18n::t;

#[component]
pub fn Home() -> Element {
    rsx! {
        body {
            h1 {
                class: "",
                { t!("name") }
            }
        }
    }
}