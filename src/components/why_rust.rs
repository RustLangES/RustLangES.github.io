use leptos::prelude::*;
use rustlanges_components::{
    button::{Variant as ButtonVariant, button_class},
    card::Card,
};

#[allow(non_snake_case)]
pub fn WhyRust() -> impl IntoView {
    view! {
        <section class="bg-light dark:bg-dark p-4 lg:p-20 w-full">
            <div class="container xl:max-w-7xl lg:px-36 mx-auto flex flex-row gap-16 flex-wrap md:flex-nowrap justify-center items-center">
                <div class="w-full md:w-1/2 flex flex-col gap-8 p-8">
                    <h2 class="text-5xl font-heading-1 font-bold text-center md:text-left">
                        Nosotros
                    </h2>
                    <p class="text-heading-2 font-heading-4 font-semibold">
                        Somos una <span class="text-primary-500">comunidad de Rust hispana</span>
                        que busca la promoción de este lenguaje.
                    </p>
                </div>
                <WhyRustExplanation />

            </div>
        </section>
    }
}

// TODO: refactor using the Carousel component maybe MAYBE, we need to check that design later
#[island]
pub fn WhyRustExplanation() -> impl IntoView {
    let explanations: &[&str] = &[
        "Rust es un lenguaje de programación de sistemas que se enfoca en la seguridad, la velocidad y la concurrencia. Su sintaxis es similar a la de C++, pero introduce conceptos nuevos que lo hacen más seguro y más fácil de usar.",
        "Rust es un lenguaje que esta cambiando la industria del desarrollo de software y resuelve problemas presentes hace más de 40 años",
        // TODO: Add more explanations
    ];
    let current = RwSignal::new(0);

    let next_phrase = move |_| {
        let step = rand::random_range(1..explanations.len());
        current.update(|i| *i = (*i + step) % explanations.len());
    };

    view! {
        <div class="w-full md:w-1/2 flex flex-col gap-8 items-center">
            <Card class="p-0 overflow-clip min-w-xs md:min-w-md">
                <h3 class="text-heading-3 font-heading-3 font-bold text-akira bg-neutral-950 text-center p-4 dark:text-[#FF6711]">
                    "¿Por qué Rust?"
                </h3>
                <div class="flex flex-col items-center gap-6 p-8">
                    <div class="grid items-center" aria-live="polite">
                        {explanations
                            .iter()
                            .enumerate()
                            .map(|(i, phrase)| {
                                view! {
                                    <p
                                        class="col-start-1 row-start-1 text-heading-3 font-body"
                                        class:invisible=move || current() != i
                                    >
                                        {*phrase}
                                    </p>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </Card>
            <button
                type="button"
                class=button_class(ButtonVariant::Secondary, None)
                on:click=next_phrase
            >
                "Revisar otro motivo"
            </button>
        </div>
    }
}
