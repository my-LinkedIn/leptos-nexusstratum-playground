#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DemoSection {
    Buttons,
    Components,
    Catalog,
    Tabs,
    Forms,
    Overlays,
    Theme,
}

impl DemoSection {
    /// Fragment d'URL de la page (`#catalog`).
    pub fn slug(self) -> String {
        format!("{self:?}").to_lowercase()
    }

    /// Page visée par `location.hash` ; la première si le fragment est inconnu.
    pub fn from_hash(hash: &str) -> Self {
        let slug = hash.trim_start_matches('#');
        DEMOS
            .iter()
            .map(|demo| demo.section)
            .find(|section| section.slug() == slug)
            .unwrap_or(Self::Buttons)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DemoDescriptor {
    pub section: DemoSection,
    pub title: &'static str,
    pub description: &'static str,
}

pub const DEMOS: &[DemoDescriptor] = &[
    DemoDescriptor {
        section: DemoSection::Buttons,
        title: "Buttons",
        description: "Button variants and interaction",
    },
    DemoDescriptor {
        section: DemoSection::Components,
        title: "Components",
        description: "Badge, card and input",
    },
    DemoDescriptor {
        section: DemoSection::Catalog,
        title: "Catalog",
        description: "All other components",
    },
    DemoDescriptor {
        section: DemoSection::Tabs,
        title: "Tabs",
        description: "Keyboard-friendly tab selection",
    },
    DemoDescriptor {
        section: DemoSection::Forms,
        title: "Forms",
        description: "Native HTML version",
    },
    DemoDescriptor {
        section: DemoSection::Overlays,
        title: "Overlays",
        description: "Leptos-only version",
    },
    DemoDescriptor {
        section: DemoSection::Theme,
        title: "Theme",
        description: "Light, dark and system palette",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_sections_are_unique() {
        for (index, demo) in DEMOS.iter().enumerate() {
            assert!(
                !DEMOS[index + 1..]
                    .iter()
                    .any(|other| other.section == demo.section)
            );
        }
    }

    #[test]
    fn hash_selects_the_page() {
        assert_eq!(DemoSection::from_hash("#catalog"), DemoSection::Catalog);
        assert_eq!(DemoSection::from_hash("#nope"), DemoSection::Buttons);
    }

    #[test]
    fn every_demo_has_metadata() {
        for demo in DEMOS {
            assert!(!demo.title.is_empty());
            assert!(!demo.description.is_empty());
        }
    }
}
