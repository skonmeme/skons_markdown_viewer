//! User settings and their rules (STANDARD §4.5, §5, §6.6, §7, §8 and §9).

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::style::automatic_margin;

/// Korean font of the default page fonts (STANDARD §8).
pub const DEFAULT_KOREAN_FONT: &str = "Apple SD Gothic Neo";

pub const FONT_SIZE_MIN: f64 = 8.0;
pub const FONT_SIZE_MAX: f64 = 48.0;
pub const FONT_SIZE_DEFAULT: f64 = 16.0;

pub const LINE_HEIGHT_MIN: f64 = 1.0;
pub const LINE_HEIGHT_MAX: f64 = 2.5;
pub const LINE_HEIGHT_DEFAULT: f64 = 1.6;

/// Range and default of the size of the window font, in points (STANDARD §8).
pub const WINDOW_FONT_SIZE_MIN: f64 = 10.0;
pub const WINDOW_FONT_SIZE_MAX: f64 = 16.0;
pub const WINDOW_FONT_SIZE_DEFAULT: f64 = 13.0;
/// Size at which the Settings window uses the window font (STANDARD §8).
pub const SETTINGS_WINDOW_FONT_SIZE: f64 = 13.0;

pub const FIXED_MARGIN_MIN: f64 = 0.0;
pub const FIXED_MARGIN_MAX: f64 = 480.0;
pub const FIXED_MARGIN_DEFAULT: f64 = 64.0;
/// Amount added or removed by the Increase/Decrease Margins commands.
pub const MARGIN_STEP: f64 = 16.0;

/// Page zoom levels offered by Zoom In and Zoom Out.
pub const ZOOM_LEVELS: [f64; 13] = [
    0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];

/// Range and default of the maximum tokens of an external LLM (STANDARD §9.1).
pub const MAX_TOKENS_MIN: u32 = 1024;
pub const MAX_TOKENS_MAX: u32 = 2_000_000;
pub const MAX_TOKENS_DEFAULT: u32 = 32 * 1024;

/// Steps of the Max tokens slider: 8K to 1M with K = 1,024.
pub const MAX_TOKENS_STEPS: [u32; 8] = [
    8 * 1024,
    16 * 1024,
    32 * 1024,
    64 * 1024,
    128 * 1024,
    256 * 1024,
    512 * 1024,
    1024 * 1024,
];

/// All persisted user settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// The chosen theme (STANDARD §8).
    pub theme: Theme,
    pub light: ThemeValues,
    pub dark: ThemeValues,
    pub custom: ThemeValues,
    pub margin_mode: MarginMode,
    /// Margin in CSS pixels used in [`MarginMode::Fixed`].
    pub fixed_margin: f64,
    /// Page zoom factor shared by all windows.
    pub zoom: f64,
    /// Model used by AI search (STANDARD §6.6).
    pub ai_model: AiModel,
    /// Settings of an external LLM, used when [`AiModel::External`] is chosen.
    pub external_llm: ExternalLlm,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            light: ThemeValues::light(),
            dark: ThemeValues::dark(),
            custom: ThemeValues::light(),
            margin_mode: MarginMode::Automatic,
            fixed_margin: FIXED_MARGIN_DEFAULT,
            zoom: 1.0,
            ai_model: AiModel::OnDevice,
            external_llm: ExternalLlm::default(),
        }
    }
}

/// The themes (STANDARD §8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    Light,
    Dark,
    /// Has no values of its own: uses those of Light or Dark, following the
    /// appearance of macOS.
    #[default]
    System,
    Custom,
}

impl Theme {
    /// The default values of the theme. Only Light and Dark have them.
    pub fn defaults(self) -> Option<ThemeValues> {
        match self {
            Self::Light => Some(ThemeValues::light()),
            Self::Dark => Some(ThemeValues::dark()),
            Self::System | Self::Custom => None,
        }
    }
}

/// The values of Light, Dark or Custom (STANDARD §8).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ThemeValues {
    pub page_text: Rgb,
    pub page_background: Rgb,
    pub page_fonts: PageFonts,
    pub window_text: Rgb,
    pub window_background: Rgb,
    pub window_font: WindowFont,
}

impl Default for ThemeValues {
    fn default() -> Self {
        Self::light()
    }
}

impl ThemeValues {
    /// The default values of Light (STANDARD §8).
    pub fn light() -> Self {
        Self {
            page_text: Rgb::new(0x1f, 0x23, 0x28),
            page_background: Rgb::new(0xff, 0xff, 0xff),
            page_fonts: PageFonts::default(),
            window_text: Rgb::new(0x1f, 0x23, 0x28),
            window_background: Rgb::new(0xec, 0xec, 0xec),
            window_font: WindowFont::default(),
        }
    }

    /// The default values of Dark (STANDARD §8).
    pub fn dark() -> Self {
        Self {
            page_text: Rgb::new(0xe6, 0xe6, 0xe6),
            page_background: Rgb::new(0x1e, 0x1e, 0x1e),
            page_fonts: PageFonts::default(),
            window_text: Rgb::new(0xe6, 0xe6, 0xe6),
            window_background: Rgb::new(0x32, 0x32, 0x32),
            window_font: WindowFont::default(),
        }
    }

    fn normalized(mut self) -> Self {
        self.page_fonts = self.page_fonts.normalized();
        self.window_font = self.window_font.normalized();
        self
    }
}

/// The fonts of the page (STANDARD §7.2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PageFonts {
    /// Font family for Latin script and everything not covered by `korean`.
    /// `None` selects the system font.
    pub latin: Option<String>,
    /// Font family for Hangul. `None` selects the system font.
    pub korean: Option<String>,
    /// Font family for code. `None` selects the system monospaced font.
    pub monospace: Option<String>,
    /// Base font size in CSS pixels.
    pub size: f64,
    /// Line height as a multiple of the font size.
    pub line_height: f64,
}

impl Default for PageFonts {
    /// The default page fonts of Light and Dark (STANDARD §8).
    fn default() -> Self {
        Self {
            latin: None,
            korean: Some(DEFAULT_KOREAN_FONT.to_owned()),
            monospace: None,
            size: FONT_SIZE_DEFAULT,
            line_height: LINE_HEIGHT_DEFAULT,
        }
    }
}

impl PageFonts {
    fn normalized(mut self) -> Self {
        for family in [&mut self.latin, &mut self.korean, &mut self.monospace] {
            normalize_family(family);
        }
        self.size = clamp_or(self.size, FONT_SIZE_MIN, FONT_SIZE_MAX, FONT_SIZE_DEFAULT);
        self.line_height = clamp_or(
            self.line_height,
            LINE_HEIGHT_MIN,
            LINE_HEIGHT_MAX,
            LINE_HEIGHT_DEFAULT,
        );
        self
    }
}

/// The font of the parts of the windows that the app draws (STANDARD §8).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowFont {
    /// Font family. `None` selects the system font.
    pub family: Option<String>,
    /// Size in points, in steps of 1 pt.
    pub size: f64,
}

impl Default for WindowFont {
    fn default() -> Self {
        Self {
            family: None,
            size: WINDOW_FONT_SIZE_DEFAULT,
        }
    }
}

impl WindowFont {
    fn normalized(mut self) -> Self {
        normalize_family(&mut self.family);
        self.size = clamp_or(
            self.size.round(),
            WINDOW_FONT_SIZE_MIN,
            WINDOW_FONT_SIZE_MAX,
            WINDOW_FONT_SIZE_DEFAULT,
        );
        self
    }
}

fn normalize_family(family: &mut Option<String>) {
    *family = family
        .take()
        .map(|f| f.trim().to_owned())
        .filter(|f| !f.is_empty());
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AiModel {
    /// Apple Foundation Model on this Mac.
    #[default]
    OnDevice,
    /// A server with the OpenAI-compatible Chat Completions API.
    External,
}

/// An external LLM (STANDARD §6.6, §9.1). Everything is empty at first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExternalLlm {
    /// Full address of the Chat Completions endpoint.
    pub url: String,
    pub model: String,
    pub options: Vec<ModelOption>,
    pub api_key: String,
    /// Largest number of tokens the model reads at once.
    pub max_tokens: u32,
}

impl Default for ExternalLlm {
    fn default() -> Self {
        Self {
            url: String::new(),
            model: String::new(),
            options: Vec::new(),
            api_key: String::new(),
            max_tokens: MAX_TOKENS_DEFAULT,
        }
    }
}

/// A key and a value added to the request body of an external LLM.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelOption {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MarginMode {
    /// Margins derived from the window width.
    #[default]
    Automatic,
    /// A margin chosen by the user.
    Fixed,
}

/// Settings saved before the themes existed: a color mode (`automatic` or
/// `custom`), the custom colors and named font sets.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct LegacySettings {
    color_mode: Option<String>,
    text_color: Option<Rgb>,
    background_color: Option<Rgb>,
    font_sets: Vec<LegacyFontSet>,
    active_font_set: Option<String>,
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct LegacyFontSet {
    name: String,
    latin: Option<String>,
    korean: Option<String>,
    monospace: Option<String>,
    size: f64,
    line_height: f64,
}

impl Default for LegacyFontSet {
    fn default() -> Self {
        let fonts = PageFonts::default();
        Self {
            name: String::new(),
            latin: fonts.latin,
            korean: fonts.korean,
            monospace: fonts.monospace,
            size: fonts.size,
            line_height: fonts.line_height,
        }
    }
}

impl LegacySettings {
    /// Moves the old settings into the themes. `automatic` becomes System,
    /// the custom colors become the page colors of Custom, whose window
    /// colors are those of Dark on a dark page and of Light otherwise. The
    /// fonts of the font set in use become the page fonts of every theme; the
    /// built-in Default set had the default page fonts.
    fn apply(self, settings: &mut Settings) {
        if self.color_mode.as_deref() == Some("custom") {
            settings.theme = Theme::Custom;
        }
        let custom = &mut settings.custom;
        if let Some(text) = self.text_color {
            custom.page_text = text;
        }
        if let Some(background) = self.background_color {
            custom.page_background = background;
        }
        let window = if custom.page_background.is_dark() {
            ThemeValues::dark()
        } else {
            ThemeValues::light()
        };
        custom.window_text = window.window_text;
        custom.window_background = window.window_background;

        let active = self.active_font_set.unwrap_or_default();
        let active = active.trim();
        if let Some(set) = self
            .font_sets
            .into_iter()
            .find(|set| set.name.trim() == active)
        {
            let fonts = PageFonts {
                latin: set.latin,
                korean: set.korean,
                monospace: set.monospace,
                size: set.size,
                line_height: set.line_height,
            };
            for values in [
                &mut settings.light,
                &mut settings.dark,
                &mut settings.custom,
            ] {
                values.page_fonts = fonts.clone();
            }
        }
    }
}

impl Settings {
    /// Parses persisted settings. Invalid input yields the defaults. Settings
    /// saved before the themes existed are moved into them.
    pub fn from_json(json: &str) -> Self {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
            return Self::default();
        };
        let mut settings = serde_json::from_value::<Settings>(value.clone()).unwrap_or_default();
        if value.get("theme").is_none()
            && let Ok(legacy) = serde_json::from_value::<LegacySettings>(value)
        {
            legacy.apply(&mut settings);
        }
        settings.normalized()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("settings are always serializable")
    }

    /// Clamps values into their valid ranges.
    pub fn normalized(mut self) -> Self {
        for values in [&mut self.light, &mut self.dark, &mut self.custom] {
            *values = std::mem::take(values).normalized();
        }
        self.fixed_margin = clamp_or(
            self.fixed_margin,
            FIXED_MARGIN_MIN,
            FIXED_MARGIN_MAX,
            FIXED_MARGIN_DEFAULT,
        );
        self.zoom = clamp_or(
            self.zoom,
            ZOOM_LEVELS[0],
            ZOOM_LEVELS[ZOOM_LEVELS.len() - 1],
            1.0,
        );
        let llm = &mut self.external_llm;
        for text in [&mut llm.url, &mut llm.model, &mut llm.api_key] {
            *text = text.trim().to_owned();
        }
        llm.max_tokens = llm.max_tokens.clamp(MAX_TOKENS_MIN, MAX_TOKENS_MAX);
        self
    }

    /// The values of `theme`; `None` for System, which has none of its own.
    pub fn values(&self, theme: Theme) -> Option<&ThemeValues> {
        match theme {
            Theme::Light => Some(&self.light),
            Theme::Dark => Some(&self.dark),
            Theme::Custom => Some(&self.custom),
            Theme::System => None,
        }
    }

    fn values_mut(&mut self, theme: Theme) -> Option<&mut ThemeValues> {
        match theme {
            Theme::Light => Some(&mut self.light),
            Theme::Dark => Some(&mut self.dark),
            Theme::Custom => Some(&mut self.custom),
            Theme::System => None,
        }
    }

    /// The theme whose values are used: System uses Light or Dark, following
    /// the appearance of macOS (STANDARD §8).
    pub fn effective_theme(&self, system_is_dark: bool) -> Theme {
        match self.theme {
            Theme::System if system_is_dark => Theme::Dark,
            Theme::System => Theme::Light,
            theme => theme,
        }
    }

    /// The values that are used.
    pub fn effective_values(&self, system_is_dark: bool) -> &ThemeValues {
        let theme = self.effective_theme(system_is_dark);
        self.values(theme)
            .expect("only System has no values of its own")
    }

    /// Changes the values of the chosen theme. System has none to change.
    pub fn edit_theme(&mut self, edit: impl FnOnce(&mut ThemeValues)) {
        let theme = self.theme;
        if let Some(values) = self.values_mut(theme) {
            edit(values);
        }
    }

    /// Returns all values of the chosen theme to its default values. Only
    /// Light and Dark have them (STANDARD §8).
    pub fn reset_theme(&mut self) {
        let theme = self.theme;
        if let (Some(defaults), Some(values)) = (theme.defaults(), self.values_mut(theme)) {
            *values = defaults;
        }
    }

    /// Margin in CSS pixels for a viewport of the given width.
    pub fn effective_margin(&self, viewport_width: f64) -> f64 {
        match self.margin_mode {
            MarginMode::Automatic => automatic_margin(viewport_width),
            MarginMode::Fixed => self.fixed_margin.min(viewport_width * 0.25),
        }
    }

    /// Increases (positive `steps`) or decreases the margin by multiples of
    /// [`MARGIN_STEP`], starting from the margin currently shown (in whole
    /// points), and switches to [`MarginMode::Fixed`] (STANDARD §5.2).
    pub fn step_margin(&mut self, viewport_width: f64, steps: i32) {
        let current = self.effective_margin(viewport_width).round();
        self.fixed_margin =
            (current + f64::from(steps) * MARGIN_STEP).clamp(FIXED_MARGIN_MIN, FIXED_MARGIN_MAX);
        self.margin_mode = MarginMode::Fixed;
    }

    pub fn zoom_in(&mut self) {
        if let Some(level) = ZOOM_LEVELS.iter().find(|&&z| z > self.zoom + 1e-6) {
            self.zoom = *level;
        }
    }

    pub fn zoom_out(&mut self) {
        if let Some(level) = ZOOM_LEVELS.iter().rev().find(|&&z| z < self.zoom - 1e-6) {
            self.zoom = *level;
        }
    }

    pub fn can_zoom_in(&self) -> bool {
        self.zoom < ZOOM_LEVELS[ZOOM_LEVELS.len() - 1] - 1e-6
    }

    pub fn can_zoom_out(&self) -> bool {
        self.zoom > ZOOM_LEVELS[0] + 1e-6
    }
}

fn clamp_or(value: f64, min: f64, max: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}

/// An sRGB color, persisted as `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn parse_hex(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#')?;
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        Some(Self::new(channel(0)?, channel(2)?, channel(4)?))
    }

    /// WCAG relative luminance in `0.0..=1.0`.
    pub fn relative_luminance(self) -> f64 {
        let linear = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// Whether the color counts as dark (STANDARD §8).
    pub fn is_dark(self) -> bool {
        self.relative_luminance() < 0.18
    }
}

impl Serialize for Rgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse_hex(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("invalid color {text:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_json_gives_defaults() {
        assert_eq!(Settings::from_json("not json"), Settings::default());
        assert_eq!(Settings::from_json("{}"), Settings::default());
    }

    #[test]
    fn default_themes_match_the_standard() {
        let settings = Settings::default();
        assert_eq!(settings.theme, Theme::System);
        let hex = |values: &ThemeValues| {
            [
                values.page_text,
                values.page_background,
                values.window_text,
                values.window_background,
            ]
            .map(Rgb::to_hex)
        };
        assert_eq!(
            hex(&settings.light),
            ["#1f2328", "#ffffff", "#1f2328", "#ececec"]
        );
        assert_eq!(
            hex(&settings.dark),
            ["#e6e6e6", "#1e1e1e", "#e6e6e6", "#323232"]
        );
        for values in [&settings.light, &settings.dark] {
            let fonts = &values.page_fonts;
            assert_eq!(fonts.latin, None);
            assert_eq!(fonts.korean.as_deref(), Some("Apple SD Gothic Neo"));
            assert_eq!(fonts.monospace, None);
            assert_eq!((fonts.size, fonts.line_height), (16.0, 1.6));
            assert_eq!(values.window_font, WindowFont::default());
            assert_eq!(
                (
                    values.window_font.family.as_deref(),
                    values.window_font.size
                ),
                (None, 13.0)
            );
        }
        // The window frame and the page can be told apart (STANDARD §8).
        for values in [&settings.light, &settings.dark] {
            assert_ne!(values.window_background, values.page_background);
        }
    }

    #[test]
    fn json_round_trip() {
        let mut settings = Settings {
            theme: Theme::Custom,
            ..Settings::default()
        };
        settings.edit_theme(|values| {
            values.page_background = Rgb::new(0x10, 0x20, 0x30);
            values.page_fonts.korean = Some("Nanum Gothic".into());
            values.window_font.family = Some("Avenir Next".into());
        });
        assert_eq!(Settings::from_json(&settings.to_json()), settings);
        let json = settings.to_json();
        assert!(json.contains("\"theme\":\"custom\""), "{json}");
        assert!(json.contains("\"pageBackground\":\"#102030\""), "{json}");
        assert!(
            Settings::default()
                .to_json()
                .contains("\"theme\":\"system\"")
        );
    }

    #[test]
    fn normalization_repairs_values() {
        let json = r#"{
            "theme": "light",
            "light": {
                "pageFonts": {"size": 200, "lineHeight": 0.1, "latin": "  ", "korean": " Nanum Gothic "},
                "windowFont": {"family": "", "size": 9.6}
            },
            "dark": {"windowFont": {"size": 30}},
            "fixedMargin": -5,
            "zoom": 9
        }"#;
        let settings = Settings::from_json(json);
        let fonts = &settings.light.page_fonts;
        assert_eq!(fonts.size, FONT_SIZE_MAX);
        assert_eq!(fonts.line_height, LINE_HEIGHT_MIN);
        assert_eq!(fonts.latin, None);
        assert_eq!(fonts.korean.as_deref(), Some("Nanum Gothic"));
        assert_eq!(settings.light.window_font.family, None);
        assert_eq!(settings.light.window_font.size, 10.0);
        assert_eq!(settings.dark.window_font.size, WINDOW_FONT_SIZE_MAX);
        assert_eq!(settings.fixed_margin, FIXED_MARGIN_MIN);
        assert_eq!(settings.zoom, 3.0);
    }

    #[test]
    fn system_uses_light_or_dark() {
        let mut settings = Settings::default();
        settings.light.page_text = Rgb::new(1, 2, 3);
        assert_eq!(settings.effective_theme(false), Theme::Light);
        assert_eq!(settings.effective_theme(true), Theme::Dark);
        assert_eq!(
            settings.effective_values(false).page_text,
            Rgb::new(1, 2, 3)
        );
        assert_eq!(settings.effective_values(true), &ThemeValues::dark());
        assert_eq!(settings.values(Theme::System), None);
        // System has nothing to change or reset.
        settings.edit_theme(|values| values.page_text = Rgb::new(9, 9, 9));
        settings.reset_theme();
        assert_eq!(settings.light.page_text, Rgb::new(1, 2, 3));

        settings.theme = Theme::Custom;
        assert_eq!(settings.effective_theme(true), Theme::Custom);
    }

    #[test]
    fn reset_returns_light_and_dark_to_their_defaults() {
        let mut settings = Settings {
            theme: Theme::Dark,
            ..Settings::default()
        };
        settings.edit_theme(|values| {
            values.window_background = Rgb::new(0, 0, 0);
            values.page_fonts.size = 20.0;
            values.window_font.size = 15.0;
        });
        assert_ne!(settings.dark, ThemeValues::dark());
        settings.reset_theme();
        assert_eq!(settings.dark, ThemeValues::dark());

        // Custom has no default values to return to.
        settings.theme = Theme::Custom;
        settings.edit_theme(|values| values.page_text = Rgb::new(5, 5, 5));
        settings.reset_theme();
        assert_eq!(settings.custom.page_text, Rgb::new(5, 5, 5));
    }

    #[test]
    fn automatic_colors_become_system() {
        let json = r##"{
            "fontSets": [],
            "activeFontSet": "Default",
            "colorMode": "automatic",
            "textColor": "#1f2328",
            "backgroundColor": "#ffffff",
            "marginMode": "fixed",
            "fixedMargin": 32,
            "zoom": 1.25,
            "aiModel": "external",
            "externalLlm": {"url": "http://localhost", "apiKey": "key"}
        }"##;
        let settings = Settings::from_json(json);
        assert_eq!(settings.theme, Theme::System);
        assert_eq!(settings.light, ThemeValues::light());
        assert_eq!(settings.dark, ThemeValues::dark());
        assert_eq!(settings.custom, ThemeValues::light());
        // Everything else is kept.
        assert_eq!(settings.margin_mode, MarginMode::Fixed);
        assert_eq!(settings.fixed_margin, 32.0);
        assert_eq!(settings.zoom, 1.25);
        assert_eq!(settings.ai_model, AiModel::External);
        assert_eq!(settings.external_llm.api_key, "key");
        // `automatic` is not written again.
        let json = settings.to_json();
        assert!(json.contains("\"theme\":\"system\""));
        assert!(!json.contains("automatic") && !json.contains("colorMode"));
    }

    #[test]
    fn custom_colors_and_the_font_set_in_use_are_kept() {
        let json = r##"{
            "fontSets": [
                {"name": "Reading", "latin": "Georgia", "korean": "Nanum Myeongjo", "size": 18, "lineHeight": 1.8},
                {"name": "Other", "size": 12}
            ],
            "activeFontSet": "Reading",
            "colorMode": "custom",
            "textColor": "#dddddd",
            "backgroundColor": "#101010"
        }"##;
        let settings = Settings::from_json(json);
        assert_eq!(settings.theme, Theme::Custom);
        let custom = &settings.custom;
        assert_eq!(custom.page_text, Rgb::new(0xdd, 0xdd, 0xdd));
        assert_eq!(custom.page_background, Rgb::new(0x10, 0x10, 0x10));
        // A dark page gets the window colors of Dark.
        assert_eq!(custom.window_text, ThemeValues::dark().window_text);
        assert_eq!(
            custom.window_background,
            ThemeValues::dark().window_background
        );
        assert_eq!(custom.window_font, WindowFont::default());
        let reading = PageFonts {
            latin: Some("Georgia".into()),
            korean: Some("Nanum Myeongjo".into()),
            monospace: None,
            size: 18.0,
            line_height: 1.8,
        };
        for values in [&settings.light, &settings.dark, &settings.custom] {
            assert_eq!(values.page_fonts, reading);
        }
        // The colors of Light and Dark are their defaults.
        assert_eq!(settings.light.page_background, Rgb::new(0xff, 0xff, 0xff));
        assert_eq!(
            settings.dark.window_background,
            ThemeValues::dark().window_background
        );
    }

    #[test]
    fn a_light_custom_page_gets_the_window_colors_of_light() {
        let settings = Settings::from_json(
            r##"{"colorMode": "custom", "textColor": "#3b3024", "backgroundColor": "#f4ecd8"}"##,
        );
        assert_eq!(settings.theme, Theme::Custom);
        assert_eq!(
            settings.custom.window_background,
            ThemeValues::light().window_background
        );
        assert_eq!(settings.custom.page_fonts, PageFonts::default());
    }

    #[test]
    fn margin_steps_start_from_effective_margin() {
        let mut settings = Settings::default();
        // The automatic margin at 1000 pt is 8 + 136 × 520 / 1440 ≈ 57.1, shown as 57.
        settings.step_margin(1000.0, 1);
        assert_eq!(settings.margin_mode, MarginMode::Fixed);
        assert_eq!(settings.fixed_margin, 73.0);
        settings.step_margin(1000.0, -2);
        assert_eq!(settings.fixed_margin, 41.0);
        // A fixed margin above 25 % of the width starts from the capped value.
        settings.fixed_margin = 300.0;
        settings.step_margin(800.0, 1);
        assert_eq!(settings.fixed_margin, 216.0);
        settings.fixed_margin = 8.0;
        settings.step_margin(1000.0, -1);
        assert_eq!(settings.fixed_margin, 0.0);
    }

    #[test]
    fn fixed_margin_is_limited_to_a_quarter_of_the_width() {
        let settings = Settings {
            margin_mode: MarginMode::Fixed,
            fixed_margin: 300.0,
            ..Settings::default()
        };
        assert_eq!(settings.effective_margin(2000.0), 300.0);
        assert_eq!(settings.effective_margin(800.0), 200.0);
    }

    #[test]
    fn zoom_levels() {
        let mut settings = Settings::default();
        settings.zoom_in();
        assert_eq!(settings.zoom, 1.1);
        settings.zoom_out();
        settings.zoom_out();
        assert_eq!(settings.zoom, 0.9);
        settings.zoom = 3.0;
        assert!(!settings.can_zoom_in());
        settings.zoom_in();
        assert_eq!(settings.zoom, 3.0);
    }

    #[test]
    fn ai_settings_default_to_the_model_on_this_mac() {
        let settings = Settings::default();
        assert_eq!(settings.ai_model, AiModel::OnDevice);
        let llm = &settings.external_llm;
        assert!(llm.url.is_empty() && llm.model.is_empty() && llm.api_key.is_empty());
        assert!(llm.options.is_empty());
        assert_eq!(llm.max_tokens, 32 * 1024);
        // Settings saved before AI search existed.
        let old = Settings::from_json(r#"{"zoom": 1.5}"#);
        assert_eq!(old.ai_model, AiModel::OnDevice);
        assert_eq!(old.external_llm, ExternalLlm::default());
    }

    #[test]
    fn ai_settings_round_trip_and_normalization() {
        let settings = Settings {
            ai_model: AiModel::External,
            external_llm: ExternalLlm {
                url: " http://localhost:11434/v1/chat/completions ".into(),
                model: "llama3".into(),
                options: vec![ModelOption {
                    key: "temperature".into(),
                    value: "0".into(),
                }],
                api_key: " key\n".into(),
                max_tokens: 10,
            },
            ..Settings::default()
        }
        .normalized();
        assert_eq!(
            settings.external_llm.url,
            "http://localhost:11434/v1/chat/completions"
        );
        assert_eq!(settings.external_llm.api_key, "key");
        assert_eq!(settings.external_llm.max_tokens, MAX_TOKENS_MIN);
        assert_eq!(Settings::from_json(&settings.to_json()), settings);
        assert!(settings.to_json().contains("\"aiModel\":\"external\""));

        let mut huge = settings.clone();
        huge.external_llm.max_tokens = u32::MAX;
        assert_eq!(huge.normalized().external_llm.max_tokens, MAX_TOKENS_MAX);
    }

    #[test]
    fn max_tokens_steps() {
        assert_eq!(MAX_TOKENS_STEPS[0], 8192);
        assert_eq!(MAX_TOKENS_STEPS[7], 1_048_576);
        assert!(MAX_TOKENS_STEPS.contains(&MAX_TOKENS_DEFAULT));
    }

    #[test]
    fn colors() {
        assert_eq!(Rgb::parse_hex("#1F2328"), Some(Rgb::new(0x1f, 0x23, 0x28)));
        assert_eq!(Rgb::parse_hex("1f2328"), None);
        assert_eq!(Rgb::parse_hex("#12345"), None);
        assert!(Rgb::new(0x1e, 0x1e, 0x1e).is_dark());
        assert!(Rgb::new(0x32, 0x32, 0x32).is_dark());
        assert!(!Rgb::new(0xff, 0xff, 0xff).is_dark());
        assert!(!Rgb::new(0xec, 0xec, 0xec).is_dark());
        assert!(!Rgb::new(0xf4, 0xec, 0xd8).is_dark());
    }
}
