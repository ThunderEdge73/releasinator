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
                onclick: move |_| {
                    nav.go_back();
                },
                "Back",
            }
        }
    }
}
