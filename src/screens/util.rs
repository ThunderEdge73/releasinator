use dioxus::{core::current_scope_id, prelude::*};
use document::eval;

#[component]
pub fn Popup(children: Element, active_state: Signal<bool>) -> Element {
    let scope_id = current_scope_id().0;
    let id = CopyValue::new(format!("popup_{scope_id}"));
    use_resource(move || {
        let is_active = active_state();
        async move {
            let js = format!("
                const dialog = document.querySelector('dialog.{id}')
                if (dialog) {{
                    if ({is_active}) {{
                        dialog.showModal();
                    }} else {{
                        dialog.close();
                    }}
                }}
                ");
            eval(js.as_str()).await?;
            Ok::<(), RenderError>(())
        }
    })().transpose()?;
    rsx! {
        dialog {
            id: "{id}",
            { children }
        }
    }
}