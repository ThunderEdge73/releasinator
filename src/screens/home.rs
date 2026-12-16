use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        h1 {
            class: "",
            "Releasinator"
        },
        input {
            type: "file",
            multiple: true,
            "Folder"
        }
    }
}