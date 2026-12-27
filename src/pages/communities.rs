use leptos::prelude::*;
use rustlanges_components::button::{Variant as ButtonVariant, button_class};

use crate::components::{
    community_avatars::CommunityAvatars, community_project::CommunityProjectSection,
    contributors::Contributors, footer::Footer, join_button::JoinButton,
    other_communities::OtherCommunities, why_rust::WhyRust,
};

#[component]
pub fn Communities() -> impl IntoView {
    view! {
        <section>
            <div class="w-full h-[65dvh] rustlang-es-background dark:bg-[#F04906]  text-akira flex items-center justify-center">
                <div class="container max-w-7xl  flex  flex-col-reverse md:flex-row items-center justify-between m-auto">
                    <div class="flex flex-col justify-center gap-8">
                        <div class="flex flex-col gap-2 justify-center not-md:items-center w-full not-md:text-center lg:text-left">
                            <p class="uppercase text-h1 font-heading-1 text-akira font-bold text-primary-500 dark:text-primary-200">
                                La comunidad
                            </p>
                            <p class="uppercase text-h1 font-heading-1 text-akira font-bold">
                                de Rust en español
                            </p>
                            <p class="text-heading-2 font-heading-4 max-w-md">
                                Un espacio donde <span class="font-bold">aprender</span>,
                                <span class="font-bold">compartir</span> y
                                <span class="font-bold">potenciar</span>
                                tus habilidades en el lenguaje.
                            </p>
                        </div>
                        <div class="flex gap-4 flex-wrap w-full not-md:justify-center not-md:items-center">
                            <JoinButton
                                title="¡Únete a la Comunidad!".to_string()
                                label_inside="¡Únete a la Comunidad!".to_string()
                                class=button_class(
                                    ButtonVariant::Primary,
                                    Some("bg-light font-body".to_string()),
                                )
                            />
                        </div>
                    </div>
                    <div class="flex flex-col justify-center items-center">
                        <img
                            src="/assets/new/images/comunidad-hero.png"
                            alt="Comunidad de Ferris"
                            class="max-w-3xs lg:max-w-md"
                        />
                        <div class="flex flex-row justify-center items-center gap-8 mt-8">
                            <div>
                                <h3 class="text-primary-500 dark:text-primary-200 text-heading-1">
                                    +1000
                                </h3>
                                <h3 class="text-primary-500 dark:text-primary-200 text-body font-body text-right">
                                    Rustáceos
                                </h3>
                            </div>
                            <CommunityAvatars />
                        </div>
                    </div>
                </div>
            </div>
        </section>
        <WhyRust />
        <CommunityProjectSection with_price=false />
        <Contributors />
        <OtherCommunities />
        <Footer />
    }
}
