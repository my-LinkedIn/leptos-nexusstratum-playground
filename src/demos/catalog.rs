//! Tous les autres composants de NexusStratum. Le comportement vient du HTML natif et de Leptos :
//! la bibliothèque ne fournit ici que des classes.

use leptos::attr::custom::CustomAttribute;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use stratum_components::{
    common::Size,
    data_display::{card::*, skeleton::*, spinner::*},
    forms::{checkbox::*, form::*, radio::*, select::*, switch::*, textarea::*},
    layout::{divider::*, stack::*},
    navigation::accordion::*,
    overlay::{alert_dialog::*, dialog::*, popover::*, toast::*, tooltip::*},
    typography::{heading::*, link::*, text::*},
    utility::{separator::*, visually_hidden::*},
};
use stratum_leptos::ButtonVariant;

use crate::ui::button;

fn s(classes: String) -> String {
    format!("stratum {classes}")
}

#[component]
fn Item(title: &'static str, children: Children) -> impl IntoView {
    view! { <article class="demo-card"><h2>{title}</h2><div class="preview">{children()}</div></article> }
}

#[component]
fn Modal(title: &'static str, classes: String, alert: bool) -> impl IntoView {
    let node = NodeRef::<leptos::html::Dialog>::new();
    let close = move |_| {
        if let Some(d) = node.get() {
            d.close();
        }
    };
    view! {
        <button type="button" class=button(ButtonVariant::Outline, Size::Md)
            on:click=move |_| { if let Some(d) = node.get() { let _ = d.show_modal(); } }>
            {title}
        </button>
        <dialog node_ref=node class="modal" aria-label=title role=alert.then_some("alertdialog")>
            <div class=s(classes)>
                <strong>{title}</strong>
                <span>"Press Escape or use a button to close."</span>
                <div class=s(HStack::classes(StackSpacing::Sm, StackAlign::Center, &None))>
                    <button type="button" class=button(ButtonVariant::Outline, Size::Sm) on:click=close>"Cancel"</button>
                    <button type="button" class=button(ButtonVariant::Default, Size::Sm) on:click=close>"Confirm"</button>
                </div>
            </div>
        </dialog>
    }
}

#[component]
pub fn CatalogDemo() -> impl IntoView {
    let (on, set_on) = signal(false);
    let (popover, set_popover) = signal(false);
    let (toast, set_toast) = signal(None::<ToastVariant>);
    let (tip_hidden, set_tip_hidden) = signal(false);
    let popover_area = NodeRef::<leptos::html::Div>::new();
    let escape = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            set_popover.set(false);
            set_tip_hidden.set(true);
        }
    });
    let outside = window_event_listener(ev::pointerdown, move |ev| {
        let target = ev.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        if let Some(area) = popover_area.get_untracked()
            && !area.contains(target.as_ref())
        {
            set_popover.set(false);
        }
    });
    on_cleanup(move || {
        escape.remove();
        outside.remove();
    });
    let label = s(FormLabel::classes(&Default::default()));
    let field = s(FormField::classes(&Default::default()));
    let separator = s(Separator::classes(&Default::default()));

    view! {
        <section class="page">
            <div class="page-heading">
                <p class="eyebrow">"CATALOG"</p>
                <h1>"Full catalog"</h1>
                <p class="lead">"The remaining NexusStratum components."</p>
            </div>
            <Item title="Typography">
                <div>
                    {[HeadingLevel::H1, HeadingLevel::H2, HeadingLevel::H3, HeadingLevel::H4, HeadingLevel::H5, HeadingLevel::H6]
                        .map(|level| {
                            let n = HeadingLevel::aria_level(&level);
                            leptos::html::div()
                                .class(Heading::classes(&HeadingProps { level, ..Default::default() }))
                                .role("heading")
                                .attr("aria-level", n.to_string())
                                .child(format!("Heading {n}"))
                        })}
                    <p class=Text::classes(&TextProps { color: TextColor::Muted, ..Default::default() })>"Muted text"</p>
                    {[(LinkVariant::Default, "Default link"), (LinkVariant::Muted, "Muted link"), (LinkVariant::Destructive, "Destructive link")]
                        .map(|(variant, name)| view! {
                            <a href="https://github.com/AutomataNexus/NexusStratum" target="_blank" rel="noopener noreferrer"
                                class=Link::classes(&LinkProps { variant, ..Default::default() })>{name}</a>" "
                        })}
                </div>
            </Item>
            <Item title="Card parts">
                <div class=crate::ui::card()>
                    <div class=CardHeader::classes(&Default::default())>
                        <h3 class=s(CardTitle::classes(&Default::default()))>"Title"</h3>
                        <p class=s(CardDescription::classes(&Default::default()))>"Description"</p>
                    </div>
                    <div class=CardContent::classes(&Default::default())>"Content"</div>
                    <div class=CardFooter::classes(&Default::default())>"Footer"</div>
                </div>
            </Item>
            <Item title="Form controls">
                <form class=format!("{} w-full max-w-sm", Form::classes(&Default::default())) on:submit=|ev| ev.prevent_default()>
                    <div class=field.clone()>
                        <label class=label.clone() for="c-select">"Select"</label>
                        <select id="c-select" class=format!("{} border", s(Select::classes(&Default::default())))>
                            <option>"Rust"</option><option>"D"</option>
                        </select>
                    </div>
                    <div class=field.clone()>
                        <label class=label.clone() for="c-text">"Textarea"</label>
                        <textarea id="c-text" class=format!("{} border", s(Textarea::classes(&Default::default()))) />
                        <p class=s(FormHelperText::classes(&FormHelperTextProps { text: String::new(), class: None, id: None }))>"Helper text"</p>
                        <p class=s(FormError::classes(&FormErrorProps { message: String::new(), class: None, id: None }))>"Example error message"</p>
                    </div>
                    <fieldset class=s(CheckboxGroup::classes(&Default::default()))>
                        <legend class=label.clone()>"Checkbox group"</legend>
                        <label><input type="checkbox" class=Checkbox::classes(&Default::default()) />" Email"</label>
                        <label><input type="checkbox" class=Checkbox::classes(&Default::default()) />" SMS"</label>
                    </fieldset>
                    <fieldset class=s(RadioGroup::classes(&Default::default()))>
                        <legend class=label.clone()>"Radio group"</legend>
                        <label><input type="radio" name="plan" class=Radio::classes(&Default::default()) checked />" Free"</label>
                        <label><input type="radio" name="plan" class=Radio::classes(&Default::default()) />" Pro"</label>
                    </fieldset>
                </form>
            </Item>
            <Item title="Switch">
                <button type="button" role="switch" aria-label="Notifications"
                    aria-checked=move || on.get().to_string()
                    data-state=move || if on.get() { "checked" } else { "unchecked" }
                    class=s(Switch::classes(&Default::default()))
                    on:click=move |_| set_on.update(|v| *v = !*v)>
                    <span class="switch-thumb"></span>
                </button>
            </Item>
            <Item title="Loading">
                <span role="status" aria-label="Loading" class=s(Spinner::classes(&Default::default()))></span>
                <div class=format!("{} h-6 w-48", Skeleton::classes(&Default::default()))></div>
            </Item>
            <Item title="Layout">
                <div class=format!("{} w-full", VStack::classes(StackSpacing::Sm, StackAlign::Stretch, &None))>
                    <span>"Above"</span><div class=s(Divider::classes(&Default::default()))></div>
                    <span>"Between"</span><div role="none" class=separator></div>
                    <span>"Below"<span class=VisuallyHidden::classes(&Default::default())>" (end)"</span></span>
                </div>
            </Item>
            <Item title="Accordion">
                <div class=format!("{} w-full", Accordion::classes(&Default::default()))>
                    {["Why Rust?", "Why Leptos?"].map(|q| view! {
                        <details name="faq" class=s(AccordionItem::classes(&Default::default()))>
                            <summary class=AccordionTrigger::classes(&Default::default())>{q}</summary>
                            <div class=AccordionContent::classes(&Default::default())><p>"Only one item stays open."</p></div>
                        </details>
                    })}
                </div>
            </Item>
            <Item title="Dialogs">
                <Modal title="Dialog" classes=Dialog::classes(&Default::default()) alert=false />
                <Modal title="Alert dialog" classes=AlertDialog::classes(&Default::default()) alert=true />
            </Item>
            <Item title="Popover and tooltip">
                <div class="preview" node_ref=popover_area>
                <button type="button" class=button(ButtonVariant::Secondary, Size::Md)
                    aria-expanded=move || popover.get().to_string()
                    on:click=move |_| set_popover.update(|v| *v = !*v)>"Popover"</button>
                <Show when=move || popover.get()>
                    <div class=s(Popover::classes(&Default::default()))>"Popover content"</div>
                </Show>
                </div>
                <span class="tip" data-hidden=move || tip_hidden.get().to_string()
                    on:pointerenter=move |_| set_tip_hidden.set(false)
                    on:focusin=move |_| set_tip_hidden.set(false)>
                    <button type="button" aria-describedby="c-tip" class=button(ButtonVariant::Ghost, Size::Md)>"Tooltip"</button>
                    <span id="c-tip" role="tooltip" class=Tooltip::classes(&Default::default())>"Helpful hint"</span>
                </span>
            </Item>
            <Item title="Toasts">
                {[(ToastVariant::Default, "Default"), (ToastVariant::Success, "Success"), (ToastVariant::Error, "Error"),
                  (ToastVariant::Warning, "Warning"), (ToastVariant::Info, "Info")]
                    .map(|(variant, name)| view! {
                        <button type="button" class=button(ButtonVariant::Outline, Size::Sm)
                            on:click=move |_| set_toast.set(Some(variant))>{name}</button>
                    })}
                <div class=Toaster::classes(&Default::default()) style="pointer-events:none" aria-live="polite">
                    {move || toast.get().map(|variant| view! {
                        <div class=s(Toast::classes(&ToastProps { variant, ..Default::default() }))>
                            <span>"Notification"</span>
                            <button type="button" class=button(ButtonVariant::Ghost, Size::Xs)
                                on:click=move |_| set_toast.set(None)>"Close"</button>
                        </div>
                    })}
                </div>
            </Item>
        </section>
    }
}
