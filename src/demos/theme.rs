use leptos::prelude::*;

#[component]
pub fn ThemeDemo(theme: ReadSignal<String>, set_theme: WriteSignal<String>) -> impl IntoView {
    view! {
        <section class="page">
            <div class="page-heading">
                <p class="eyebrow">"FOUNDATIONS"</p>
                <h1>"Theme preview"</h1>
                <p class="lead">"Switch the playground's local CSS palette."</p>
            </div>
            <article class="demo-card">
                <h2>"Appearance"</h2>
                <div class="preview">
                    <label class="field compact">
                        <span>"Color mode"</span>
                        <select
                            on:change=move |ev| set_theme.set(event_target_value(&ev))>
                            <option value="system" prop:selected=move || theme.get() == "system">"System"</option>
                            <option value="light" prop:selected=move || theme.get() == "light">"Light"</option>
                            <option value="dark" prop:selected=move || theme.get() == "dark">"Dark"</option>
                        </select>
                    </label>
                </div>
                <div class="theme-swatch">
                    <div class="swatch-card">"Surface"</div>
                    <div class="swatch-card accent">"Accent"</div>
                    <div class="swatch-card muted">"Muted"</div>
                </div>
                <p class="hint">"This is the playground's CSS theme preview. Colors come from NexusStratum theme tokens; your choice is saved in this browser."</p>
            </article>
        </section>
    }
}
