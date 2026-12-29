use leptos::prelude::*;

use crate::ui::{BADGE_VARIANTS, badge, card, input};

/// Contrôle volontairement minimal, pour illustrer les états du champ.
fn email_state(value: &str) -> Option<bool> {
    (!value.is_empty()).then(|| {
        value
            .split_once('@')
            .is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.'))
    })
}

#[component]
pub fn ComponentsDemo() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let state = move || email_state(&email.get());

    view! {
        <section class="page">
            <div class="page-heading">
                <p class="eyebrow">"COMPONENTS"</p>
                <h1>"Badge, Card and Input"</h1>
                <p class="lead">"Styled with NexusStratum class builders."</p>
            </div>
            <article class="demo-card">
                <h2>"Badge"</h2>
                <div class="preview">
                    {BADGE_VARIANTS.map(|(variant, name)| view! { <span class=badge(variant)>{name}</span> })}
                </div>
            </article>
            <article class="demo-card">
                <h2>"Card"</h2>
                <div class=card()>
                    <h3>"NexusStratum card"</h3>
                    <p>"Background, border and text follow the theme tokens."</p>
                </div>
            </article>
            <article class="demo-card">
                <h2>"Input"</h2>
                <input type="email" aria-label="Email" placeholder="name@example.com"
                    class=move || input(state())
                    aria-invalid=move || (state() == Some(false)).to_string()
                    prop:value=move || email.get()
                    on:input=move |ev| set_email.set(event_target_value(&ev)) />
                <p class="hint">{move || match state() {
                    None => "Type an email address.",
                    Some(true) => "Looks valid.",
                    Some(false) => "Incomplete address.",
                }}</p>
            </article>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_states() {
        assert_eq!(email_state(""), None);
        assert_eq!(email_state("a@b.mg"), Some(true));
        assert_eq!(email_state("a@b"), Some(false));
    }
}
