use leptos::ev;
use leptos::prelude::*;

use stratum_leptos::{ButtonVariant, Size};

use crate::demos::{
    advanced::AdvancedDemo, buttons::ButtonsDemo, catalog::CatalogDemo, components::ComponentsDemo,
    forms::FormsDemo, navigation::TabsDemo, theme::ThemeDemo,
};
use crate::registry::{DEMOS, DemoSection};

#[component]
pub fn App() -> impl IntoView {
    let current = || DemoSection::from_hash(&window().location().hash().unwrap_or_default());
    let (active, set_active) = signal(current());
    let navigation = window_event_listener(ev::hashchange, move |_| set_active.set(current()));
    on_cleanup(move || navigation.remove());

    let (theme, set_theme) = crate::theme::persisted();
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

                    <a class=primary_button_class
                        href="https://github.com/my-LinkedIn/leptos-nexusstratum-playground">
                        "GitHub"
                    </a>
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
                                    <a
                                        href=format!("#{}", section.slug())
                                        class=move || {
                                            if active.get() == section { "nav-item active" } else { "nav-item" }
                                        }
                                        aria-current=move || {
                                            if active.get() == section { "page" } else { "false" }
                                        }
                                    >
                                        <span class="nav-item-title">
                                            {demo.title}
                                        </span>

                                        <span class="nav-item-description">
                                            {demo.description}
                                        </span>
                                    </a>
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
