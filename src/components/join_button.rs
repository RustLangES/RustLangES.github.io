use leptos::{html, prelude::*};
use rustlanges_components::{
    button::{Button, Variant as ButtonVariant}
};
use super::join_dialog::JoinDialog;

#[island]
pub fn JoinButton(class: String) -> impl IntoView {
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
            label="Súmate"
        />
        <JoinDialog dialog_ref />
    }
}

