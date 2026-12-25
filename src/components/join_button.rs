use super::join_dialog::JoinDialog;
use leptos::{html, prelude::*};
use rustlanges_components::button::{Button, Variant as ButtonVariant};

#[island]
pub fn JoinButton(
    title: String, 
    #[prop(into, optional)] label_inside: Option<String>, 
    class: String
) -> impl IntoView {
    let dialog_ref = NodeRef::<html::Dialog>::new();

    view! {
        <Button
            variant=ButtonVariant::Primary
            class=class
            on_click=move |_| {
                if let Some(dialog) = dialog_ref.get() {
                    let _ = dialog.show_modal();
                }
            }
            label=title.clone()
        />
        <JoinDialog title=label_inside.unwrap_or(format!("{title} a")) dialog_ref />
    }
}
