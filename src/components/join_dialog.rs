use leptos::{ev::MouseEvent, html, prelude::*};
use rustlanges_components::{
    button::{Variant as ButtonVariant, button_class},
    icons::{Close, Discord, Github, Linkedin, Telegram, Youtube},
};

#[component]
pub fn JoinDialog(dialog_ref: NodeRef<html::Dialog>) -> impl IntoView {
    let links = [
        ("https://discord.rustlang-es.org", "Discord", view! { <Discord /> }.into_any()),
        ("https://t.me/rust_es", "Telegram", view! { <Telegram /> }.into_any()),
        ("https://github.com/RustLangES", "GitHub", view! { <Github /> }.into_any()),
        ("https://www.linkedin.com/company/rustlanges", "LinkedIn", view! { <Linkedin /> }.into_any()),
        ("https://www.youtube.com/@RustLangEnEspanol", "YouTube", view! { <Youtube /> }.into_any()),
    ];

    let close_action = move |e: MouseEvent| {
        if e.target() == e.current_target() && let Some(dialog) = dialog_ref.get() {
            dialog.close();
        }
    };

    view! {
        <dialog
            node_ref=dialog_ref
            class="rustlanges-card m-auto w-[calc(100%-2rem)] max-w-sm p-0 backdrop:bg-black/50"
            on:click=close_action
        >
            <div class="flex flex-col gap-6 p-6">
                <div class="flex items-center justify-between gap-4">
                    <p id="join-popup-title" class="heading dark:text-white text-[20px] uppercase">
                        "Súmate"
                    </p>
                    <form method="dialog">
                        <button class=button_class(ButtonVariant::Icon, None) aria-label="Cerrar">
                            <Close size=20 />
                        </button>
                    </form>
                </div>
                <div class="flex flex-col gap-4 font-body">
                    {links
                        .into_iter()
                        .map(|(href, label, icon)| {
                            view! {
                                <a
                                    class=button_class(
                                        ButtonVariant::Secondary,
                                        Some("w-full justify-start".to_string()),
                                    )
                                    href=href
                                    target="_blank"
                                    rel="noopener"
                                >
                                    {icon}
                                    {label}
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </dialog>
    }
}