use leptos::prelude::*;
use rustlanges_components::button::{Variant as ButtonVariant, button_class};

use crate::components::{
    challenges::DailyChallenges, channels::Channels, footer::Footer, resources::Resources,
};

#[component]
pub fn Aprende() -> impl IntoView {
    view! {
        <div class="w-full md:min-h-[65dvh] py-12 md:py-0 rustlang-es-background-secondary dark:bg-[#3E1C96CC] flex items-center justify-center">
            <div class="w-full container desktop:max-w-desktop px-4 flex flex-col-reverse md:flex-row items-center justify-between gap-8 m-auto">
                <div class="flex flex-col justify-between items-center md:items-start gap-8 text-center md:text-left">
                    <div class="flex flex-col gap-4">
                        <p class="uppercase text-akira heading text-[28px] tablet:text-[32px] desktop:text-[48px]">
                            "Aprende Rust" <br />
                            <span class="text-primary-500">"En Español"</span>
                        </p>
                        <p class="text-heading-2 font-heading-4 max-w-md">
                            "Roadmap de aprendizaje, libros, guías y más. Explora todos los recursos y ¡empieza tu viaje! 🚀"
                        </p>
                    </div>
                    <a
                        class=button_class(ButtonVariant::Secondary, None)
                        href="https://roadmap.sh/r?id=65368278035e8d1be72b3dec"
                        target="_blank"
                    >
                        "Ir al Roadmap"
                    </a>
                </div>
                <img
                    src="/assets/new/logos/logo-minified-a.svg"
                    alt="Aprende Rust en Español"
                    class="w-full md:w-auto md:min-w-xs lg:min-w-sm xl:min-w-lg"
                />
            </div>
        </div>
        <Resources />
        <DailyChallenges />
        <Channels />
        <Footer />
    }
}
