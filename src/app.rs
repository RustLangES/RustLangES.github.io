use crate::context::theme_provider::{THEME_SCRIPT, ThemeProvider};
use leptos::prelude::*;
use leptos_meta::{MetaTags, provide_meta_context};
#[cfg(not(feature = "events"))]
use leptos_router::MatchNestedRoutes;
#[cfg(feature = "events")]
use leptos_router::any_nested_route::AnyNestedRoute;

use leptos_router::{
    SsrMode, StaticSegment,
    components::{Route, Router, Routes},
    path,
    static_routes::StaticRoute,
};

use crate::{
    components::{HeadInformation, Header},
    pages::{Aprende, Communities, Contributors, Index},
};

#[cfg(feature = "events")]
use crate::pages::Events;
use leptos_router::any_nested_route::IntoAnyNestedRoute;
#[cfg(feature = "events")]
use leptos_router::components::ParentRoute;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <script>{THEME_SCRIPT}</script>

                // <meta name="theme-color" media="(prefers-color-scheme: light)" content="#fed7aa"/>
                // <meta name="theme-color" media="(prefers-color-scheme: dark)" content="#181811"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options islands=true />
                <MetaTags />

                <script type="text/javascript">
                    (function(c,l,a,r,i,t,y){
                        if ("localhost0.0.0.0::0192.168.0.1192.168.1.1".includes(document.location.hostname)) return;
                        c[a]=c[a]||function(){(c[a].q=c[a].q||[]).push(arguments)};
                        t=l.createElement(r);t.async=1;t.src="https://www.clarity.ms/tag/"+i;
                        y=l.getElementsByTagName(r)[0];y.parentNode.insertBefore(t,y);
                    })(window, document, "clarity", "script", "n5sqsldiw7");
                </script>
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}
use leptos_meta::Body;
// use leptos::html::Body;
#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        <ThemeProvider>
            <Router>
                <HeadInformation />
                <Body
                    {..}
                    class="bg-light dark:bg-neutral-950 text-neutral-950 dark:text-light"
                        .to_string()
                />
                <main>
                    <Header />
                    <Routes fallback=|| "Not found.">
                        <Route
                            path=StaticSegment("/")
                            view=Index
                            ssr=SsrMode::Static(StaticRoute::new())
                        />
                        <Route
                            path=path!("aprende")
                            view=Aprende
                            ssr=SsrMode::Static(StaticRoute::new())
                        />
                        <Route
                            path=path!("comunidad")
                            view=Communities
                            ssr=SsrMode::Static(StaticRoute::new())
                        />
                        <Route
                            path=path!("colaboradores")
                            view=Contributors
                            ssr=SsrMode::Static(StaticRoute::new())
                        />
                        <ExperimentalRoutes />
                    </Routes>
                </main>
            // <Footer />
            </Router>
        </ThemeProvider>
    }
}

#[cfg(feature = "events")]
#[component]
fn experimental_routes() -> impl MatchNestedRoutes + Clone {
    view! {
        <ParentRoute path=path!("") view=Index>
            <Route path=path!("eventos") view=Events ssr=SsrMode::Static(StaticRoute::new()) />
        </ParentRoute>
    }
    .into_inner()
    .into_any_nested_route()
}

#[cfg(not(feature = "events"))]
#[component]
fn ExperimentalRoutes() -> impl MatchNestedRoutes + Clone {
    ().into_any_nested_route()
}
