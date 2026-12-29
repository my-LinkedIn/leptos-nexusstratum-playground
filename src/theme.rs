//! Jetons de thème NexusStratum et choix persistant.

use leptos::prelude::*;

use stratum_leptos::Theme;

const KEY: &str = "nexusstratum-theme";

/// Variables `--stratum-*`, rattachées au sélecteur `data-theme` de l'application.
pub fn css() -> String {
    let theme = Theme::default();
    let light = theme.to_css_variables().replacen(":root", ".app-shell", 1);
    let dark = theme.to_dark_css_variables();
    let forced = dark.replacen(".dark", ".app-shell[data-theme=\"dark\"]", 1);
    let system = dark.replacen(".dark", ".app-shell[data-theme=\"system\"]", 1);
    // Contrastes relevés au niveau WCAG AA sur les valeurs claires par défaut.
    let contrast = ".app-shell { --stratum-color-destructive: 0 72% 45%; --stratum-color-muted-fg: 215.4 16.3% 42%; }\n";
    format!("{light}{contrast}{forced}@media (prefers-color-scheme: dark) {{\n{system}}}\n")
}

fn parse(stored: Option<String>) -> String {
    stored
        .filter(|value| matches!(value.as_str(), "light" | "dark" | "system"))
        .unwrap_or_else(|| "system".into())
}

/// Signal du thème, relu au démarrage et enregistré à chaque changement.
pub fn persisted() -> (ReadSignal<String>, WriteSignal<String>) {
    let storage = || window().local_storage().ok().flatten();
    let stored = storage().and_then(|s| s.get_item(KEY).ok().flatten());
    let (theme, set_theme) = signal(parse(stored));
    Effect::new(move |_| {
        let value = theme.get();
        if let Some(s) = storage() {
            // Un stockage refusé ou plein ne doit pas bloquer l'interface.
            let _ = s.set_item(KEY, &value);
        }
    });
    (theme, set_theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_values_fall_back_to_system() {
        assert_eq!(parse(Some("dark".into())), "dark");
        assert_eq!(parse(Some("pink".into())), "system");
        assert_eq!(parse(None), "system");
    }

    #[test]
    fn css_targets_the_app_shell() {
        let css = css();
        assert!(css.contains(".app-shell[data-theme=\"dark\"]"));
        assert!(!css.contains(":root"));
    }
}
