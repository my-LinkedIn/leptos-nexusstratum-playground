use leptos::prelude::*;

use crate::ui::{BUTTON_VARIANTS, SIZES, button};

#[component]
pub fn ButtonsDemo() -> impl IntoView {
    let (last, set_last) = signal("none".to_string());

    view! {
        <section class="page">
            <div class="page-heading">
                <p class="eyebrow">"FOUNDATIONS"</p>
                <h1>"Buttons"</h1>
                <p class="lead">"Every NexusStratum variant in every size."</p>
            </div>
            {BUTTON_VARIANTS.map(|(variant, name)| view! {
                <article class="demo-card">
                    <h2>{name}</h2>
                    <div class="preview">
                        {SIZES.map(|(size, label)| view! {
                            <button type="button" class=button(variant, size)
                                on:click=move |_| set_last.set(format!("{name} {label}"))>
                                {label}
                            </button>
                        })}
                    </div>
                </article>
            })}
            <p class="hint" role="status">{move || format!("Last clicked: {}", last.get())}</p>
        </section>
    }
}
