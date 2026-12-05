use dioxus::prelude::*;

use super::current_year;
use crate::{
    app::Route,
    model::{Exchange, Pool},
    server,
};

#[component]
pub fn Home() -> Element {
    let year = current_year();
    let pools = use_resource(server::list_pools);
    let draws = use_resource(move || server::list_year(year));

    rsx! {
        match (&*pools.read(), &*draws.read()) {
            (Some(Ok(pools)), Some(Ok(draws))) => rsx! {
                HomeBody { year, pools: pools.clone(), draws: draws.clone() }
            },
            (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! {
                div { class: "error-box", "Couldn't load the exchange: {e}" }
            },
            _ => rsx! { div { class: "loading", "Loading…" } },
        }
    }
}

#[component]
fn HomeBody(year: i32, pools: Vec<Pool>, draws: Vec<Exchange>) -> Element {
    rsx! {
        header { class: "hero",
            div { class: "hero-copy",
                p { class: "eyebrow", "Christmas {year}" }
                h1 {
                    "It's the most wonderful time!"
                }
                p {
                    if draws.is_empty() {
                        "Once the draw is run, your name and your person will be waiting here — along with the letter for this year."
                    } else {
                        "Find your name in the ring and follow the arrow to whoever you're shopping for. Get inspired and creative with this year's letter."
                    }
                }
            }

            if draws.iter().any(|draw| draw.letter.is_some()) {
                div { class: "letter-mark", "aria-hidden": "true",
                    div { class: "ornament" }
                }
            }
        }

        section { class: "section",
            div { class: "section-head",
                h2 { "Pools" }
                span { class: "count", "{pools.len()}" }
            }

            if pools.is_empty() {
                div { class: "empty-cta",
                    strong { "No pools yet" }
                    "Create a pool in Manage, add the family, then run the first draw."
                }
            } else {
                div { class: "pool-grid",
                    for pool in pools.iter() {
                        {
                            let draw = draws.iter().find(|d| d.pool_id == pool.id);
                            rsx! {
                                Link {
                                    key: "{pool.id}",
                                    class: "pool-card",
                                    to: Route::PoolPage { slug: pool.slug.clone() },
                                    if draw.is_some_and(|d| d.letter.is_some()) {
                                        span { class: "pool-card-letter", "aria-hidden": "true" }
                                    }
                                    h3 { "{pool.name}" }
                                    p {
                                        {pool.description.clone().unwrap_or_else(|| "—".to_string())}
                                    }
                                    div { class: "pool-card-meta",
                                        span { "{pool.member_count} members" }
                                        match draw {
                                            Some(d) => rsx! { span { "{d.pairings.len()} pairings" } },
                                            None => rsx! { span { "not drawn" } },
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
