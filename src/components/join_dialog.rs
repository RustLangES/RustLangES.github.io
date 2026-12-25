use leptos::{ev::MouseEvent, html, prelude::*};
use rustlanges_components::{
    button::{Variant as ButtonVariant, button_class},
    icons::{Close, Discord, Github, Linkedin, Telegram, Youtube},
};

use super::{
    icons::{InstagramIcon, TwitchIcon},
    join_link::JoinLink,
};

#[component]
pub fn JoinDialog(title: String, dialog_ref: NodeRef<html::Dialog>) -> impl IntoView {
    let close_action = move |e: MouseEvent| {
        if e.target() == e.current_target()
            && let Some(dialog) = dialog_ref.get()
        {
            dialog.close();
        }
    };
    // TODO: a nice to have could be in the future take analytics about what the people
    // prefers to do with this buttons

    view! {
        <dialog
            node_ref=dialog_ref
            class="rustlanges-card m-auto w-[calc(100%-2rem)] max-w-sm p-0 backdrop:bg-black/50"
            on:click=close_action
        >
            <div class="flex flex-col gap-6 p-6">
                <div class="flex items-center justify-between gap-4">
                    <p class="heading dark:text-white text-[20px] uppercase">{title.clone()}</p>
                    <form method="dialog">
                        <button class=button_class(ButtonVariant::Icon, None) aria-label="Cerrar">
                            <Close size=20 />
                        </button>
                    </form>
                </div>
                <div class="flex flex-col gap-4 font-body">
                    <p class="text-center text-subtitle-2 font-semibold dark:text-white">
                        "Nuestros grupos:"
                    </p>
                    <div class="grid grid-cols-2 gap-3">
                        <JoinLink
                            href="https://discord.rustlang-es.org"
                            label="Discord"
                            variant=ButtonVariant::Primary
                            class="h-auto w-full flex-col gap-1 px-2 py-3"
                        >
                            <Discord />
                        </JoinLink>
                        <JoinLink
                            href="https://t.me/rust_es"
                            label="Telegram"
                            variant=ButtonVariant::Primary
                            class="h-auto w-full flex-col gap-1 px-2 py-3"
                        >
                            <Telegram />
                        </JoinLink>
                    </div>
                </div>
                <div class="flex items-center gap-3 font-body">
                    <span class="flex-1 border-t-2 border-dashed border-neutral-400"></span>
                    <span class="text-subtitle-2 font-semibold dark:text-white">"O"</span>
                    <span class="flex-1 border-t-2 border-dashed border-neutral-400"></span>
                </div>
                <div class="flex flex-col gap-4 font-body">
                    <p class="text-center text-subtitle-2 font-semibold dark:text-white">
                        "síguenos en:"
                    </p>
                    <div class="grid grid-cols-3 gap-3">
                        <JoinLink
                            href="https://github.com/RustLangES"
                            label="GitHub"
                            variant=ButtonVariant::Secondary
                            class="h-auto w-full flex-col gap-1 px-2 py-3"
                        >
                            <Github />
                        </JoinLink>
                        <JoinLink
                            href="https://www.linkedin.com/company/rustlanges"
                            label="LinkedIn"
                            variant=ButtonVariant::Secondary
                            class="h-auto w-full flex-col gap-1 px-2 py-3"
                        >
                            <Linkedin />
                        </JoinLink>
                        <JoinLink
                            href="https://www.youtube.com/@RustLangEnEspanol"
                            label="YouTube"
                            variant=ButtonVariant::Secondary
                            class="h-auto w-full flex-col gap-1 px-2 py-3"
                        >
                            <Youtube />
                        </JoinLink>
                    </div>

                    <div class="flex flex-wrap justify-center gap-4">
                        <JoinLink
                            href="https://www.instagram.com/rustlanges/"
                            label="Instagram"
                            variant=ButtonVariant::Text
                            class="h-auto gap-2 px-2 py-1 [&>svg]:size-5"
                        >
                            <InstagramIcon />
                        </JoinLink>
                        <JoinLink
                            href="https://www.twitch.tv/rustlanges"
                            label="Twitch"
                            variant=ButtonVariant::Text
                            class="h-auto gap-2 px-2 py-1 [&>svg]:size-5"
                        >
                            <TwitchIcon />
                        </JoinLink>
                    </div>
                </div>
            </div>
        </dialog>
    }
}
