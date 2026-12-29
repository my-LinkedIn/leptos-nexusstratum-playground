use leptos::prelude::*;

mod app;
mod demos;
mod registry;
mod theme;
mod ui;

fn main() {
    mount_to_body(app::App);
}
