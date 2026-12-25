use leptos::prelude::*;
use rustlanges_components::button::{Variant as ButtonVariant, button_class};

#[component]
pub fn JoinLink(
    href: &'static str,
    label: &'static str,
    variant: ButtonVariant,
    class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <a
            class=button_class(variant, Some(class.to_string()))
            href=href
            target="_blank"
            rel="noopener"
        >
            {children()}
            {label}
        </a>
    }
}
