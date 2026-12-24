
use dioxus::prelude::*;
use dioxus_i18n::t;

use crate::{AppState, backend::config::{AppConfig, Mod}, screens::{Route, util::{Back, button_style}}};

#[component]
pub fn ViewMods() -> Element {
    let nav = navigator();
    let state = use_context::<AppState>();
    let mods;
    let mut help_msg;
    let curr_user = &state.config.read().curr_user;
    let all_mods = &state.config.read().mods;
    match curr_user {
        None => {
            mods = Vec::new();
            help_msg = "no_user";
        },
        Some(user) => {
            let user_mods = all_mods.get(user);
            match user_mods {
                Some(m) => {
                    mods = m.clone();
                    help_msg = "";
                },
                None => {
                    mods = Vec::new();
                    help_msg = "no_mods";
                }
            };
        },
    };
    if mods.is_empty() && help_msg.is_empty() {
        help_msg = "no_mods";
    };
    rsx! {
        div {
            if !help_msg.is_empty() {
                div {
                    { t!(help_msg) },
                }
            }
            { mods.iter().map(|m| rsx! { ModInfoBlock { curr_mod: m.clone() }}) },
            if curr_user.is_some() {
                div {
                    div {
                        button {
                            class: button_style("green", 200),
                            onclick: move |_| {
                                nav.push(Route::RegisterMod);
                            },
                            "Register a Mod",
                        },
                    },
                }
            }
            { Back() }
        }
    }
}

#[component]
pub fn ModInfoBlock(curr_mod: Mod) -> Element {
    rsx! {
        div {
            div {
                div {
                    { curr_mod.steamodded_metadata.name },
                },
                div {
                    { curr_mod.steamodded_metadata.author.join(", ") },
                },
                div {
                    { t!("smods_ver", ver: { curr_mod.steamodded_metadata.version }) },
                },
                div {
                    { t!("ts_ver", ver: { curr_mod.thunderstore_metadata.version_number }) },
                },
            },
            div {
                //TODO: Add buttons to publish mod
            }
        },
    }
}