use egui::{FontData, FontDefinitions, FontFamily};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FontFamilyChoice {
    SystemDefault,
    #[default]
    Inter,
    IbmPlexSans,
    OpenSans,
    FiraSans,
    PlusJakartaSans,
    JetBrainsMono,
    Custom,
}

impl FontFamilyChoice {
    pub fn label(&self) -> &'static str {
        match self {
            Self::SystemDefault => "Built-in Default",
            Self::Inter => "Inter (Open Source)",
            Self::IbmPlexSans => "IBM Plex Sans (Open Source)",
            Self::OpenSans => "Open Sans (Open Source)",
            Self::FiraSans => "Fira Sans (Open Source)",
            Self::PlusJakartaSans => "Plus Jakarta Sans (Open Source)",
            Self::JetBrainsMono => "JetBrains Mono (Open Source)",
            Self::Custom => "Custom TTF/OTF File",
        }
    }

    pub fn license(&self) -> &'static str {
        match self {
            Self::SystemDefault => "egui Built-in",
            Self::Inter
            | Self::IbmPlexSans
            | Self::OpenSans
            | Self::FiraSans
            | Self::PlusJakartaSans
            | Self::JetBrainsMono => "SIL Open Font License 1.1",
            Self::Custom => "User Provided",
        }
    }

    pub fn category(&self) -> &'static str {
        match self {
            Self::SystemDefault => "Default",
            Self::Inter | Self::IbmPlexSans | Self::OpenSans | Self::FiraSans => "Humanist Sans",
            Self::PlusJakartaSans => "Geometric Sans",
            Self::JetBrainsMono => "Monospace",
            Self::Custom => "Custom",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Inter,
            Self::IbmPlexSans,
            Self::OpenSans,
            Self::FiraSans,
            Self::PlusJakartaSans,
            Self::JetBrainsMono,
            Self::SystemDefault,
            Self::Custom,
        ]
    }
}

const INTER_TTF: &[u8] = include_bytes!("../assets/fonts/Inter.ttf");
const JETBRAINS_MONO_TTF: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono.ttf");

#[cfg(feature = "bundled-extra-fonts")]
const IBM_PLEX_SANS_TTF: &[u8] = include_bytes!("../assets/fonts/IBMPlexSans.ttf");
#[cfg(not(feature = "bundled-extra-fonts"))]
const IBM_PLEX_SANS_TTF: &[u8] = INTER_TTF;

#[cfg(feature = "bundled-extra-fonts")]
const OPEN_SANS_TTF: &[u8] = include_bytes!("../assets/fonts/OpenSans.ttf");
#[cfg(not(feature = "bundled-extra-fonts"))]
const OPEN_SANS_TTF: &[u8] = INTER_TTF;

#[cfg(feature = "bundled-extra-fonts")]
const FIRA_SANS_TTF: &[u8] = include_bytes!("../assets/fonts/FiraSans-Regular.ttf");
#[cfg(not(feature = "bundled-extra-fonts"))]
const FIRA_SANS_TTF: &[u8] = INTER_TTF;

#[cfg(feature = "bundled-extra-fonts")]
const PLUS_JAKARTA_SANS_TTF: &[u8] = include_bytes!("../assets/fonts/PlusJakartaSans.ttf");
#[cfg(not(feature = "bundled-extra-fonts"))]
const PLUS_JAKARTA_SANS_TTF: &[u8] = INTER_TTF;

pub fn embedded_font_bytes(choice: FontFamilyChoice) -> Option<&'static [u8]> {
    match choice {
        FontFamilyChoice::Inter => Some(INTER_TTF),
        FontFamilyChoice::IbmPlexSans => Some(IBM_PLEX_SANS_TTF),
        FontFamilyChoice::OpenSans => Some(OPEN_SANS_TTF),
        FontFamilyChoice::FiraSans => Some(FIRA_SANS_TTF),
        FontFamilyChoice::PlusJakartaSans => Some(PLUS_JAKARTA_SANS_TTF),
        FontFamilyChoice::JetBrainsMono => Some(JETBRAINS_MONO_TTF),
        FontFamilyChoice::SystemDefault | FontFamilyChoice::Custom => None,
    }
}

pub fn build_font_definitions(
    choice: FontFamilyChoice,
    custom_ttf_path: Option<&str>,
) -> Result<FontDefinitions, String> {
    let mut defs = FontDefinitions::default();

    // Always register JetBrains Mono as the primary monospace font when available
    if let Some(jb_bytes) = embedded_font_bytes(FontFamilyChoice::JetBrainsMono) {
        defs.font_data.insert(
            "tcraft_jetbrains_mono".to_string(),
            FontData::from_static(jb_bytes),
        );
        if let Some(mono) = defs.families.get_mut(&FontFamily::Monospace) {
            mono.insert(0, "tcraft_jetbrains_mono".to_string());
        }
    }

    match choice {
        FontFamilyChoice::SystemDefault => Ok(defs),
        FontFamilyChoice::Custom => {
            let path_str = custom_ttf_path
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "Select a .ttf or .otf font file path first".to_string())?;
            let bytes = std::fs::read(Path::new(path_str))
                .map_err(|e| format!("Failed to read font '{}': {}", path_str, e))?;
            defs.font_data
                .insert("tcraft_custom".to_string(), FontData::from_owned(bytes));
            if let Some(prop) = defs.families.get_mut(&FontFamily::Proportional) {
                prop.insert(0, "tcraft_custom".to_string());
            }
            Ok(defs)
        }
        other => {
            let bytes = embedded_font_bytes(other)
                .ok_or_else(|| format!("No embedded font data for {}", other.label()))?;
            let key = format!("tcraft_{:?}", other);
            defs.font_data
                .insert(key.clone(), FontData::from_static(bytes));
            if let Some(prop) = defs.families.get_mut(&FontFamily::Proportional) {
                prop.insert(0, key.clone());
            }
            if other == FontFamilyChoice::JetBrainsMono {
                if let Some(mono) = defs.families.get_mut(&FontFamily::Monospace) {
                    mono.insert(0, key);
                }
            }
            Ok(defs)
        }
    }
}

pub fn apply_font_to_egui(
    ctx: &egui::Context,
    choice: FontFamilyChoice,
    custom_ttf_path: Option<&str>,
) -> Result<(), String> {
    let defs = build_font_definitions(choice, custom_ttf_path)?;
    ctx.set_fonts(defs);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_open_source_fonts_load_and_build_definitions() {
        for choice in FontFamilyChoice::all() {
            if *choice == FontFamilyChoice::Custom {
                let err = build_font_definitions(*choice, None).unwrap_err();
                assert!(err.contains("Select a .ttf"));
                continue;
            }
            let defs = build_font_definitions(*choice, None)
                .unwrap_or_else(|e| panic!("Font {:?} failed to load: {}", choice, e));
            assert!(!defs.families.is_empty());
        }
    }
}
