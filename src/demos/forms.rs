use leptos::prelude::*;

#[component]
pub fn FormsDemo() -> impl IntoView {
    let (accepted, set_accepted) = signal(false);
    let (newsletter, set_newsletter) = signal(true);
    let (language, set_language) = signal("Rust".to_string());
    let (country, set_country) = signal(String::new());

    view! {
        <section class="page">
            <div class="page-heading">
                <p class="eyebrow">"FORMS"</p>
                <h1>"Form controls"</h1>
                <p class="lead">"Native, accessible HTML controls with reactive Leptos state."</p>
            </div>

            <article class="demo-card">
                <h2>"Checkboxes"</h2>
                <label class="check-row">
                    <input type="checkbox" checked=move || accepted.get()
                        on:change=move |ev| set_accepted.set(event_target_checked(&ev)) />
                    <span>"I accept the terms and conditions"</span>
                </label>
                <label class="check-row">
                    <input type="checkbox" checked=move || newsletter.get()
                        on:change=move |ev| set_newsletter.set(event_target_checked(&ev)) />
                    <span>"Subscribe to the newsletter"</span>
                </label>
                <p class="hint">{move || format!("Accepted: {} · Newsletter: {}", accepted.get(), newsletter.get())}</p>
            </article>

            <article class="demo-card">
                <h2>"Select"</h2>
                <label class="field">
                    <span>"Programming language"</span>
                    <select prop:value=move || language.get()
                        on:change=move |ev| set_language.set(event_target_value(&ev))>
                        <option value="Rust">"Rust"</option>
                        <option value="TypeScript">"TypeScript"</option>
                        <option value="Go">"Go"</option>
                        <option value="D">"D"</option>
                    </select>
                </label>
                <p class="hint">{move || format!("Selected: {}", language.get())}</p>
            </article>

            <article class="demo-card">
                <h2>"Searchable suggestions"</h2>
                <label class="field">
                    <span>"Country"</span>
                    <input class="text-input" list="country-options" placeholder="Start typing..."
                        prop:value=move || country.get()
                        on:input=move |ev| set_country.set(event_target_value(&ev)) />
                </label>
                <datalist id="country-options">
                    <option value="Madagascar"></option>
                    <option value="Mauritius"></option>
                    <option value="Seychelles"></option>
                    <option value="Comoros"></option>
                    <option value="France"></option>
                    <option value="Japan"></option>
                </datalist>
                <p class="hint">{move || if country.get().is_empty() { "No value entered".to_string() } else { format!("Current value: {}", country.get()) }}</p>
                <p class="hint">"This is a native datalist input, not a custom ARIA combobox."</p>
            </article>
        </section>
    }
}
