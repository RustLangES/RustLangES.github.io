use leptos::prelude::*;
use rustlanges_components::{avatar::Avatar, card::Card, icons::Github, tag::Tag};

use crate::models::GithubUser;

#[allow(unused_variables)]
#[component]
pub fn ProjectCard(
    #[prop(into)] title: &'static str,
    #[prop(into)] description: &'static str,
    #[prop()] users: Vec<GithubUser>,
    #[prop()] label: AnyView,
    #[prop(optional, default = "")] badge_color: &'static str,
    #[prop(optional)] link: Option<&'static str>,
    #[prop(optional)] topics: Option<&'static [&'static str]>,
) -> impl IntoView {
    let avatars = users
        .iter()
        .enumerate()
        .map(|(i, user)| {
            let class = if i == 0 {
                "border-black"
            } else {
                "-ml-2 border-black"
            };
            view! { <Avatar class=class url=user.avatar alt=user.username /> }
        })
        .collect_view();

    let badge_classes = format!(
        "flex w-fit project-card-badge ml-6  px-5 pb-1 pt-2 items-center justify-center gap-2 text-black border-2 border-b-0 border-black before:bg-orange-400 {badge_color}"
    );

    view! {
        <div class="shrink-0 snap-start w-[80%] min-w-[15rem] max-w-xs lg:w-auto flex flex-col">
            <div class=badge_classes>{label}</div>
            <Card class="relative grow max-w-xs lg:max-w-md min-h-80 md:min-h-96 flex flex-col justify-between gap-4">
                <div id="card-body-1" class="flex flex-col gap-2">
                    <h3 class="text-h4">{title}</h3>
                    <p class="text-paragraph-1">{description}</p>
                </div>
                <div class="flex flex-col items-center justify-between [&>*]:-ml-2">
                    <div class="flex gap-2 flex-wrap">
                        {topics
                            .iter()
                            .map(|kind| {
                                kind
                                    .iter()
                                    .map(|topic| view! { <Tag label=format!("#{topic}") /> })
                                    .collect_view()
                            })
                            .collect_view()}
                    </div>
                    <div class="w-full flex items-center justify-between [&>*]:-ml-2">
                        <div class="flex items-center justify-center ">{avatars}</div>

                        <a
                            class="rounded-full border border-black dark:border-white p-1"
                            href=link
                            target="_blank"
                        >
                            <Github size=40 />
                        </a>
                    </div>

                </div>
            </Card>
        </div>
    }
}
