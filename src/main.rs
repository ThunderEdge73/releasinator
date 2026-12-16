#![cfg_attr(feature = "bundle", windows_subsystem = "windows")]

mod screens;
mod backend;

use dioxus::prelude::*;
use dioxus_i18n::prelude::*;
use unic_langid::langid;
use screens::*;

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
    rsx! {
        document::Stylesheet { href: CSS },
        Router::<Route>{},
    }
}