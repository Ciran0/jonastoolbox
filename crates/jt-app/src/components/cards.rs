//! Printable login cards, shown once after accounts are created or passwords reset.

use crate::api::Credentials;
use crate::browser;
use crate::i18n::use_texts;
use leptos::prelude::*;

/// Shows the cards in `cards` (nothing when empty) with Print and Close buttons.
/// Only this section is printed (see `.print-area` in the stylesheet).
#[component]
pub fn CredentialCards(
    /// Credentials to show; cleared by the Close button.
    cards: RwSignal<Vec<Credentials>>,
) -> impl IntoView {
    let t = use_texts();
    move || {
        (!cards.with(Vec::is_empty)).then(|| {
            let host = browser::host();
            view! {
                <section class="card print-area">
                    <div class="no-print">
                        <h2 class="card-title">{t.cards_title}</h2>
                        <p class="warning">{t.cards_hint}</p>
                        <button class="button" on:click=|_| browser::print()>{t.print}</button>
                        " "
                        <button class="link-button" on:click=move |_| cards.set(Vec::new())>{t.close}</button>
                    </div>
                    <div class="cards-grid">
                        {cards
                            .get()
                            .into_iter()
                            .map(|c| {
                                view! {
                                    <div class="login-card">
                                        <p class="login-card-site">{format!("{} : {host}", t.card_address)}</p>
                                        <p class="login-card-name">{c.display_name}</p>
                                        <p>{t.username} " : " <code>{c.username}</code></p>
                                        <p>{t.password} " : " <code>{c.password}</code></p>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>
            }
        })
    }
}
