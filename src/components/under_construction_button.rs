use leptos::{ev::PointerEvent, prelude::*};
use rustlanges_components::button::{Button, Variant as ButtonVariant};

#[island]
pub fn UnderConstructionButton(
    #[prop(into)] label: String,
    #[prop(into, optional)] class: Option<String>,
    #[prop(into, optional)] variant: Option<ButtonVariant>,
) -> impl IntoView {
    let popover_ref: NodeRef<leptos::html::Div> = NodeRef::new();

    let show_popover = move || {
        if let Some(popover) = popover_ref.get() {
            _ = popover.show_popover()
        }
    };

    let hide_popover = move || {
        if let Some(popover) = popover_ref.get() {
            _ = popover.hide_popover()
        }
    };

    let pointerenter = move |ev: PointerEvent| {
        if ev.pointer_type() == "mouse" {
            show_popover();
        }
    };

    let pointerleave = move |ev: PointerEvent| {
        if ev.pointer_type() == "mouse" {
            hide_popover();
        }
    };

    view! {
        <Button
            disabled=true
            on:pointerenter=pointerenter
            on:pointerleave=pointerleave
            popovertarget="explanation"
            variant=variant.unwrap_or(ButtonVariant::Secondary)
            class=format!("in-construction sponsor-button {}", class.unwrap_or_default())
            on_click=|_| {}
            label=label
        />
        <div node_ref=popover_ref popover="auto" class="popover" id="explanation">
            "¡Aún en construcción!"
        </div>
    }
}
