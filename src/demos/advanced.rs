use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

#[component]
pub fn AdvancedDemo() -> impl IntoView {
    let (popover_open, set_popover_open) = signal(false);
    let (toast_open, set_toast_open) = signal(false);
    let (tooltip_open, set_tooltip_open) = signal(false);

    let popover_area = NodeRef::<leptos::html::Div>::new();

    let escape = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            set_popover_open.set(false);
            set_tooltip_open.set(false);
        }
    });
    let outside = window_event_listener(ev::pointerdown, move |ev| {
        let target = ev.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        if let Some(area) = popover_area.get_untracked()
            && !area.contains(target.as_ref())
        {
            set_popover_open.set(false);
        }
    });
    on_cleanup(move || {
        escape.remove();
        outside.remove();
    });

    view! {
        <section class="page">
            <div class="page-heading">
                <p class="eyebrow">"OVERLAYS"</p>
                <h1>"Popover, tooltip and toast"</h1>
                <p class="lead">"Small overlay interaction examples using Leptos state."</p>
            </div>

            <article class="demo-card">
                <h2>"Popover"</h2>
                <div class="preview overlay-stage" node_ref=popover_area>
                    <button class="button primary" type="button"
                        aria-expanded=move || popover_open.get().to_string()
                        aria-controls="popover-panel"
                        on:click=move |_| set_popover_open.update(|open| *open = !*open)>
                        {move || if popover_open.get() { "Close popover" } else { "Open popover" }}
                    </button>
                    <Show when=move || popover_open.get()>
                        <div id="popover-panel" class="popover-panel" role="dialog" aria-label="Example popover">
                            <strong>"Popover content"</strong>
                            <p>"This panel is controlled by a Leptos signal."</p>
                            <button class="button secondary" type="button" on:click=move |_| set_popover_open.set(false)>"Dismiss"</button>
                        </div>
                    </Show>
                </div>
            </article>

            <article class="demo-card">
                <h2>"Tooltip"</h2>
                <div class="preview">
                    <div class="tooltip-wrap">
                        <button class="button secondary" type="button"
                            aria-describedby="tooltip-text"
                            on:mouseenter=move |_| set_tooltip_open.set(true)
                            on:mouseleave=move |_| set_tooltip_open.set(false)
                            on:focus=move |_| set_tooltip_open.set(true)
                            on:blur=move |_| set_tooltip_open.set(false)>
                            "Hover or focus"
                        </button>
                        <Show when=move || tooltip_open.get()>
                            <span id="tooltip-text" class="tooltip" role="tooltip">"Helpful additional information"</span>
                        </Show>
                    </div>
                </div>
                <p class="hint">"Demo limitation: tooltip dismissal and touch behavior are intentionally minimal."</p>
            </article>

            <article class="demo-card">
                <h2>"Toast"</h2>
                <div class="preview">
                    <button class="button primary" type="button" on:click=move |_| set_toast_open.set(true)>"Show toast"</button>
                    <Show when=move || toast_open.get()>
                        <div class="toast" role="status" aria-live="polite">
                            <span>"Your action completed successfully."</span>
                            <button class="toast-dismiss" type="button" aria-label="Dismiss notification"
                                on:click=move |_| set_toast_open.set(false)>"×"</button>
                        </div>
                    </Show>
                </div>
            </article>
        </section>
    }
}
