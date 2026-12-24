use dioxus::{core::current_scope_id, prelude::*};
use document::eval;

pub trait PopupState {
    fn toggle_state(&mut self);
    fn is_active(&self) -> bool;
}

#[component]
pub fn Popup<T: 'static + PopupState>(children: Element, active_state: Signal<T>) -> Element {
    let scope_id = current_scope_id().0;
    let id = CopyValue::new(format!("popup_{scope_id}"));
    use_resource(move || {
        let is_active = active_state.read().is_active();
        async move {
            let js = format!(
                "
                const dialog = document.querySelector('dialog#{id}')
                if (dialog) {{
                    dialog.closedBy = 'none'
                    if ({is_active}) {{
                        dialog.showModal();
                    }} else {{
                        dialog.close();
                    }}
                }}
                "
            );
            eval(js.as_str()).await?;
            Ok::<(), RenderError>(())
        }
    })()
    .transpose()?;
    rsx! {
        dialog {
            class: "
            [&::backdrop]:!m-0 [&::backdrop]:!p-0
            [&::backdrop]:!border-0 opacity-100
            [@starting-style]:opacity-0 backdrop-opacity-0
            [@starting-style]:backdrop-opacity-0
            bg-b-grey/70
            w-screen h-screen overflow-hide
            max-w-screen max-h-screen
            ",
            id: "{id}",
            { children }
        }
    }
}

#[component]
pub fn Back() -> Element {
    let nav = navigator();
    rsx! {
        div {
            button {
                class: button_style("filter", 200),
                onclick: move |_| {
                    nav.go_back();
                },
                "Back",
            }
        }
    }
}

pub fn button_style(color: &'static str, minw: usize) -> String {
    format!("bg-b-{color} hover:bg-b-dark{color} rounded-lg p-1
        min-w-[{minw}px] disabled:bg-b-darkgrey text-shadow-lg/70
        text-shadow-black")
}