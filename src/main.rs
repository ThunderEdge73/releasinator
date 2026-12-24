#![cfg_attr(feature = "bundle", windows_subsystem = "windows")]

mod screens;
mod backend;

use std::io::ErrorKind;

use dioxus::prelude::*;
use dioxus_i18n::prelude::*;
use unic_langid::langid;
use screens::*;

use crate::backend::config::{AppConfig, User, get_app_config, init_app_config_dir};

static CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    use_init_i18n(|| {
        I18nConfig::new(langid!("en-US"))
            .with_locale((langid!("en-US"), include_str!("../i18n/en-US.ftl")))
    });
    let mut log = vec![];
    let cfg = use_signal(|| get_app_config().unwrap_or_else(|e| {
        if e.kind() != ErrorKind::NotFound {
            log.push(e.to_string());
        }
        AppConfig::default()
    }));
    use_context_provider(|| AppState { error_log: log, config: cfg } );
    rsx! {
        document::Stylesheet { href: CSS },
        body {
            class: "font-m6x11 text-2xl text-center text-white h-screen align-middle bg-gray-500",
            Router::<Route>{},
        }
        
    }
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Signal<AppConfig>,
    pub error_log: Vec<String>,
}

pub fn get_app_state() -> Signal<AppConfig> {
    consume_context::<AppState>().config
}