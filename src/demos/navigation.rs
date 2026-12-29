use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use stratum_components::navigation::tabs::{Tab as STab, TabList, TabPanel};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Overview,
    Details,
    Settings,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Details => "Details",
            Self::Settings => "Settings",
        }
    }

    fn all() -> [Self; 3] {
        [Self::Overview, Self::Details, Self::Settings]
    }

    fn id(self) -> String {
        format!("tab-{}", self.label().to_lowercase())
    }

    /// Onglet visé par une touche de navigation, ou `None` pour les autres touches.
    fn after_key(self, key: &str) -> Option<Self> {
        let all = Self::all();
        let index = self as usize;
        match key {
            "ArrowRight" => Some(all[(index + 1) % all.len()]),
            "ArrowLeft" => Some(all[(index + all.len() - 1) % all.len()]),
            "Home" => Some(all[0]),
            "End" => Some(all[all.len() - 1]),
            _ => None,
        }
    }
}

fn focus(id: &str) {
    if let Some(element) = document().get_element_by_id(id)
        && let Ok(element) = element.dyn_into::<web_sys::HtmlElement>()
    {
        let _ = element.focus();
    }
}

#[component]
pub fn TabsDemo() -> impl IntoView {
    let (selected, set_selected) = signal(Tab::Overview);

    view! {
        <section class="page">
            <div class="page-heading">
                <p class="eyebrow">"NAVIGATION"</p>
                <h1>"Tabs"</h1>
                <p class="lead">"A controlled tab example. Select a tab to update its panel."</p>
            </div>
            <article class="demo-card">
                <div class=TabList::classes(&Default::default()) role="tablist" aria-label="Example sections">
                    <For
                        each=|| Tab::all().to_vec()
                        key=|tab| *tab as u8
                        children=move |tab| {
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    id=tab.id()
                                    aria-controls="tab-panel"
                                    tabindex=move || if selected.get() == tab { "0" } else { "-1" }
                                    on:keydown=move |ev| {
                                        if let Some(next) = tab.after_key(&ev.key()) {
                                            ev.prevent_default();
                                            set_selected.set(next);
                                            focus(&next.id());
                                        }
                                    }
                                    class=format!("stratum cursor-pointer {}", STab::classes(&Default::default()))
                                    data-state=move || if selected.get() == tab { "active" } else { "inactive" }
                                    aria-selected=move || (selected.get() == tab).to_string()
                                    on:click=move |_| set_selected.set(tab)
                                >
                                    {tab.label()}
                                </button>
                            }
                        }
                    />
                </div>
                <div class=TabPanel::classes(&Default::default()) id="tab-panel" role="tabpanel" tabindex="0"
                    aria-labelledby=move || selected.get().id()>
                    {move || match selected.get() {
                        Tab::Overview => "This is the overview panel.".to_string(),
                        Tab::Details => "This panel contains additional details.".to_string(),
                        Tab::Settings => "This panel represents configuration settings.".to_string(),
                    }}
                </div>
                <p class="hint">"Use the arrow keys, Home and End to move between tabs."</p>
            </article>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_wrap_around() {
        assert_eq!(Tab::Settings.after_key("ArrowRight"), Some(Tab::Overview));
        assert_eq!(Tab::Overview.after_key("ArrowLeft"), Some(Tab::Settings));
        assert_eq!(Tab::Details.after_key("Enter"), None);
    }
}
