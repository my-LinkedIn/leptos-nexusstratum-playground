use leptos::prelude::*;

use stratum_leptos::{ButtonVariant, Size};

use crate::demos::{
    advanced::AdvancedDemo, buttons::ButtonsDemo, catalog::CatalogDemo, components::ComponentsDemo,
    forms::FormsDemo, navigation::TabsDemo, theme::ThemeDemo,
};
use crate::registry::{DEMOS, DemoSection};

#[component]
pub fn App() -> impl IntoView {
    let (active, set_active) = signal(DemoSection::Buttons);

    let (theme, set_theme) = crate::theme::persisted();
    let (clicks, set_clicks) = signal(0_u32);
    let primary_button_class = crate::ui::button(ButtonVariant::Default, Size::Md);

    view! {
        <div class="app-shell" data-theme=move || theme.get()>
            <style>{crate::theme::css()}</style>
            <header class="topbar">
                <div class="brand">
                    <div class="brand-mark">"N"</div>
                    <div>
                        <div class="brand-title">"NexusStratum Playground"</div>
                        <div class="brand-subtitle">
                            "Leptos 0.8 · WebAssembly"
                        </div>
                    </div>
                </div>

                <div class="topbar-actions">
                    <span class="status-pill">"CSR demo"</span>

                    <button
                        type="button"
                        class=primary_button_class
                        on:click=move |_| set_clicks.update(|n| *n += 1)
                    >
                        {move || format!("NexusStratum Button · {}", clicks.get())}
                    </button>
                </div>
            </header>

            <div class="workspace">
                <aside class="sidebar">
                    <div class="sidebar-heading">"COMPONENTS"</div>

                    <nav aria-label="Component demonstrations">
                        <For
                            each=|| DEMOS.to_vec()
                            key=|demo| demo.section
                            children=move |demo| {
                                let section = demo.section;

                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if active.get() == section {
                                                "nav-item active"
                                            } else {
                                                "nav-item"
                                            }
                                        }
                                        aria-current=move || {
                                            if active.get() == section {
                                                "page"
                                            } else {
                                                "false"
                                            }
                                        }
                                        on:click=move |_| {
                                            set_active.set(section);
                                        }
                                    >
                                        <span class="nav-item-title">
                                            {demo.title}
                                        </span>

                                        <span class="nav-item-description">
                                            {demo.description}
                                        </span>
                                    </button>
                                }
                            }
                        />
                    </nav>

                    <div class="sidebar-footer">
                        "Built with Rust, Leptos and NexusStratum"
                    </div>
                </aside>

                <main class="main-content">
                    {move || {
                        match active.get() {
                            DemoSection::Buttons => {
                                view! { <ButtonsDemo/> }.into_any()
                            }
                            DemoSection::Components => {
                                view! { <ComponentsDemo/> }.into_any()
                            }
                            DemoSection::Catalog => view! { <CatalogDemo/> }.into_any(),
                            DemoSection::Tabs => {
                                view! { <TabsDemo/> }.into_any()
                            }
                            DemoSection::Forms => {
                                view! { <FormsDemo/> }.into_any()
                            }
                            DemoSection::Overlays => {
                                view! { <AdvancedDemo/> }.into_any()
                            }
                            DemoSection::Theme => {
                                view! { <ThemeDemo theme set_theme/> }.into_any()
                            }
                        }
                    }}
                </main>
            </div>
        </div>
    }
}
