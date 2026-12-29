# NexusStratum Playground

A small Leptos client-side application scaffold using Trunk and NexusStratum.

## Stack

- Rust stable, edition 2024
- Leptos 0.8.23 (CSR)
- NexusStratum Leptos adapter 0.1.0 (`nexus-stratum-leptos`)
- Tailwind CSS 4.1.18 (downloaded by Trunk)
- Trunk 0.22.x
- `wasm32-unknown-unknown`

## Prerequisites (Windows PowerShell)

```powershell
rustup update stable
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

Check your versions:

```powershell
rustc --version
cargo --version
trunk --version
```

## Run

Extract the ZIP, open PowerShell in the project directory, then:

```powershell
cargo check --target wasm32-unknown-unknown
trunk serve --open
```

Trunk serves the application locally and rebuilds it when source files change.

## Validate

```powershell
.\scripts\validate.ps1
```

## Linux

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
./scripts/validate.sh
```

## Included demos

- Buttons: 6 NexusStratum variants in 5 sizes.
- Components: NexusStratum Badge, Card and Input.
- Catalog: the remaining styled components.
- Tabs: controlled tab selection.
- Forms: checkbox, select and native datalist suggestions.
- Overlays: basic popover, tooltip and toast demonstrations.
- Theme: local CSS palette preview.

The top bar button takes its classes from NexusStratum `Button::classes`. Tailwind does not scan dependency sources, so they are listed in `tailwind.css`; a unit test fails if one is missing.

## Important scope and limitations

This is a runnable starter bundle intended for local compilation and experimentation, not a production-ready accessible component library.

- Version 0.1.0 of the adapter exports class builders, not Leptos components: there is no `ThemeProvider` or `<Button>` component.
- Most interactive examples use native HTML controls with Leptos signals. They are not all NexusStratum components.
- Tabs support arrow keys, Home and End.
- The Dialog/focus-trap pattern is not included in this baseline.
- The searchable country field uses native `<datalist>`, not a custom ARIA combobox.
- The theme uses NexusStratum tokens and is saved in `localStorage`.
- `Cargo.lock` is included for reproducible builds.

If a NexusStratum adapter API has changed in the registry version resolved on your machine, check the compiler diagnostic against the official docs before changing the architecture.

## Project layout

```text
nexusstratum-playground/
├── Cargo.toml
├── Cargo.lock
├── tailwind.css
├── Trunk.toml
├── index.html
├── style.css
├── README.md
├── scripts/
│   └── validate.ps1
└── src/
    ├── main.rs
    ├── app.rs
    ├── registry.rs
    └── demos/
        ├── mod.rs
        ├── buttons.rs
        ├── navigation.rs
        ├── forms.rs
        ├── advanced.rs
        └── theme.rs
```

## References

- NexusStratum Leptos guide: https://stratum-ui.com/docs/leptos.html
- NexusStratum repository: https://github.com/AutomataNexus/NexusStratum
- Leptos: https://github.com/leptos-rs/leptos
- Trunk: https://trunkrs.dev/

## Navigation

Each page has its own URL fragment, such as `#catalog`.

## CI/CD

`.github/workflows/ci.yml` runs `scripts/validate.sh` on every push and pull request, and publishes the default branch to GitHub Pages. Enable it once under **Settings → Pages → Source: GitHub Actions**. The project folder must be the repository root.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.

Third-party attribution for NexusStratum is in [NOTICE](NOTICE).

Unless you state otherwise, any contribution you intentionally submit for inclusion in this project, as defined in the Apache-2.0 license, is dual licensed as above, without additional terms or conditions.
