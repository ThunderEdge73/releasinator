mod screens;
mod backend;

use dioxus::prelude::*;
use screens::*;

static CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(app);
}

#[component]
fn app() -> Element {
    rsx! {
        document::Stylesheet { href: CSS },
        Router::<Route>{},
    }
}