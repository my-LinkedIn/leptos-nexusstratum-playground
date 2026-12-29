use leptos::prelude::*;

mod app;
mod demos;
mod registry;
mod theme;
mod ui;

fn main() {
    if let Some(loading) = document().get_element_by_id("loading") {
        loading.remove();
    }
    mount_to_body(app::App);
}
