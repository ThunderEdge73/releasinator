use dioxus::prelude::*;
use dioxus_i18n::t;

#[component]
pub fn Home() -> Element {
    rsx! {
        body {
            class: "flex flex-row h-screen font-[m6x11] text-xl",
            div {
                class: "flex-1 p-2",
                div {
                    class: "",
                    "Github: Not logged in"
                },
                div {
                    class: "",
                    "Thunderstore: Not authenticated"
                }
            },
            div {
                class: "flex-1 p-2 text-center content-center",
                div {
                    class: "flex flex-col justify-center items-center gap-1",
                    div {
                        class: "p-2",
                        "Releasinator"
                    },
                    div {
                        class: "bg-[#aaaaaa] p-2",
                        "Release Mod"
                    },
                    div {
                        class: "bg-[#aaaaaa] p-2",
                        "Settings"
                    },
                }
            },
            div {
                class: "flex-1 p-2",
            },
        }
    }
}