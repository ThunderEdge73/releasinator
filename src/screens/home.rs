use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        body {
            h1 {
                class: "",
                "Releasinator"
            }
        }
    }
}