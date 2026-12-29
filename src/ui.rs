//! Classes NexusStratum utilisées par l'application.

use stratum_components::forms::input::InputVariant;
use stratum_leptos::{
    Badge, BadgeProps, BadgeVariant, Button, ButtonProps, ButtonVariant, Card, CardProps, Input,
    InputProps, Size,
};

pub const BUTTON_VARIANTS: [(ButtonVariant, &str); 6] = [
    (ButtonVariant::Default, "Default"),
    (ButtonVariant::Destructive, "Destructive"),
    (ButtonVariant::Outline, "Outline"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Ghost, "Ghost"),
    (ButtonVariant::Link, "Link"),
];
pub const SIZES: [(Size, &str); 5] = [
    (Size::Xs, "Xs"),
    (Size::Sm, "Sm"),
    (Size::Md, "Md"),
    (Size::Lg, "Lg"),
    (Size::Xl, "Xl"),
];
pub const BADGE_VARIANTS: [(BadgeVariant, &str); 4] = [
    (BadgeVariant::Default, "Default"),
    (BadgeVariant::Secondary, "Secondary"),
    (BadgeVariant::Destructive, "Destructive"),
    (BadgeVariant::Outline, "Outline"),
];

// `stratum` remet à zéro le style natif (voir style.css).
pub fn button(variant: ButtonVariant, size: Size) -> String {
    Button::classes(&ButtonProps {
        variant,
        size,
        class: Some("stratum cursor-pointer".into()),
        ..Default::default()
    })
}

pub fn badge(variant: BadgeVariant) -> String {
    Badge::classes(&BadgeProps {
        variant,
        class: Some("stratum".into()),
    })
}

pub fn card() -> String {
    Card::classes(&CardProps {
        class: Some("stratum border-border p-6 max-w-sm".into()),
    })
}

/// `None` : champ vide ; `Some(valide)` sinon.
pub fn input(valid: Option<bool>) -> String {
    let classes = Input::classes(&InputProps {
        variant: match valid {
            None => InputVariant::Default,
            Some(true) => InputVariant::Success,
            Some(false) => InputVariant::Error,
        },
        class: Some("stratum border max-w-sm".into()),
        ..Default::default()
    });
    if valid.is_none() {
        return classes;
    }
    // La base garde ses couleurs neutres, qui l'emporteraient sur la couleur d'état.
    classes
        .split_whitespace()
        .filter(|class| !matches!(*class, "border-input" | "focus-visible:ring-ring"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn used() -> Vec<String> {
        let mut all = vec![card(), input(None), input(Some(true)), input(Some(false))];
        for (variant, _) in BUTTON_VARIANTS {
            all.extend(SIZES.map(|(size, _)| button(variant, size)));
        }
        all.extend(BADGE_VARIANTS.map(|(variant, _)| badge(variant)));
        all
    }

    #[test]
    fn input_state_colour_is_not_overridden() {
        assert!(!input(Some(false)).contains("border-input"));
        assert!(input(None).contains("border-input"));
    }

    /// Tailwind ne scanne pas les sources des dépendances : la liste doit rester complète.
    #[test]
    fn tailwind_lists_every_class() {
        let listed: Vec<&str> = include_str!("../tailwind.css")
            .lines()
            .filter_map(|line| line.strip_prefix("@source inline(\""))
            .filter_map(|rest| rest.strip_suffix("\");"))
            .flat_map(str::split_whitespace)
            .collect();
        let classes = used().join(" ");
        let missing: Vec<&str> = classes
            .split_whitespace()
            .filter(|class| *class != "stratum" && !listed.contains(class))
            .collect();
        assert!(missing.is_empty(), "classes absentes : {missing:?}");
    }
}
