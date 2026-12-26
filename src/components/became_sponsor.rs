use leptos::{ev::PointerEvent, prelude::*};
use rustlanges_components::button::{Button, Variant as ButtonVariant};

#[component]
pub fn BecameSponsorSection() -> impl IntoView {
    view! {
        <section class="flex flex-col justify-center items-center w-full gap-8 py-12 md:py-20 rustlang-es-background dark:bg-neutral-950">
            <div class="container px-4 flex flex-col justify-center items-center gap-6">
                <h2 class="text-heading-2 md:text-heading-1 font-bold text-center">
                    Conviértete en
                    <span class="text-secondary-700 dark:text-primary-500">Sponsor</span>
                </h2>
                <p class="text-center text-paragraph-1 mb-2 md:mb-8 max-w-xl">
                    "Queremos que nadie se vea limitado en el acceso al conocimiento por razones económicas. "
                    <span class="font-bold">
                        Con tu apoyo puedes ayudarnos a lograr que nuestras acciones lleguen a todas las personas interesadas en Rust
                    </span>
                </p>
                <SponsorButton />
            </div>
        </section>
    }
}

#[island]
pub fn SponsorButton() -> impl IntoView {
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

    let pointerenter = move |mut ev: PointerEvent| {
        if ev.pointer_type() == "mouse" {
            show_popover();
        }
    };

    let pointerleave = move |mut ev: PointerEvent| {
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
            variant=ButtonVariant::Secondary
            class="in-construction sponsor-button"
            on_click=|_| {}
            label="Ser Sponsor"
        />
        <div node_ref=popover_ref popover="auto" class="popover" id="explanation">
            "¡Aún en construcción!"
        </div>
    }
}
