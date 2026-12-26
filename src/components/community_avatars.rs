use leptos::prelude::*;
use rand::seq::IndexedRandom;
use rustlanges_components::avatar::Avatar;

use crate::{extras::CONTRIBUTORS, models::Contributor};

#[island]
pub fn CommunityAvatars() -> impl IntoView {
    let contributors: RwSignal<Vec<&'static Contributor>> =
        RwSignal::new(CONTRIBUTORS.iter().take(4).collect());

    Effect::new(move |_| {
        let random_contributors =
            CONTRIBUTORS.sample_weighted(&mut rand::rng(), 4, |c| c.contributions);

        let Ok(sample) = random_contributors else {
            return;
        };
        contributors.set(sample.collect());
    });

    view! {
        <div class="flex items-center justify-center">
            {move || {
                contributors
                    .get()
                    .into_iter()
                    .map(|c| {
                        view! {
                            <Avatar
                                class="-ml-4 first:ml-0 border-black"
                                url=c.avatar
                                alt=c.display_name()
                                size=64
                            />
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}
