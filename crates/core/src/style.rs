//! Generation of the user stylesheet from settings
//! (STANDARD §5, §7 and §8).

use std::fmt::Write;

use crate::highlight::{Theme as CodeTheme, theme_css};
use crate::settings::{MarginMode, PageFonts, Settings, ThemeValues};

/// Smallest automatic margin, in CSS pixels.
pub const AUTO_MARGIN_MIN: f64 = 8.0;
/// Viewport width up to which the automatic margin stays at its minimum.
pub const AUTO_MARGIN_THRESHOLD: f64 = 480.0;
/// Viewport width at which both automatic margins together take
/// [`AUTO_MARGIN_SHARE`] of the width. From there the margin grows more
/// slowly.
pub const AUTO_MARGIN_SHARE_WIDTH: f64 = 1920.0;
/// Share of the width taken by both automatic margins together at
/// [`AUTO_MARGIN_SHARE_WIDTH`].
pub const AUTO_MARGIN_SHARE: f64 = 0.15;
/// Largest automatic margin, in CSS pixels.
pub const AUTO_MARGIN_MAX: f64 = 196.0;
/// Viewport width from which the automatic margin stays at
/// [`AUTO_MARGIN_MAX`].
pub const AUTO_MARGIN_MAX_WIDTH: f64 = 3840.0;
/// Automatic margin at [`AUTO_MARGIN_SHARE_WIDTH`].
const AUTO_MARGIN_AT_SHARE_WIDTH: f64 = AUTO_MARGIN_SHARE_WIDTH * AUTO_MARGIN_SHARE / 2.0;
/// Margin gained between the threshold and [`AUTO_MARGIN_SHARE_WIDTH`].
const AUTO_MARGIN_RISE: f64 = AUTO_MARGIN_AT_SHARE_WIDTH - AUTO_MARGIN_MIN;
/// Width over which [`AUTO_MARGIN_RISE`] is gained.
const AUTO_MARGIN_RUN: f64 = AUTO_MARGIN_SHARE_WIDTH - AUTO_MARGIN_THRESHOLD;
/// Margin gained between [`AUTO_MARGIN_SHARE_WIDTH`] and
/// [`AUTO_MARGIN_MAX_WIDTH`].
const AUTO_MARGIN_SLOW_RISE: f64 = AUTO_MARGIN_MAX - AUTO_MARGIN_AT_SHARE_WIDTH;
/// Width over which [`AUTO_MARGIN_SLOW_RISE`] is gained.
const AUTO_MARGIN_SLOW_RUN: f64 = AUTO_MARGIN_MAX_WIDTH - AUTO_MARGIN_SHARE_WIDTH;
/// A fixed margin never exceeds this share of the viewport width.
pub const FIXED_MARGIN_MAX_RATIO: f64 = 0.25;

/// Font family alias that maps Hangul code points to the Korean font.
pub const KOREAN_FAMILY_ALIAS: &str = "smv-korean";

/// Unicode blocks routed to the Korean font: Hangul Jamo, Hangul
/// Compatibility Jamo, Hangul Jamo Extended-A, Hangul Syllables, Hangul Jamo
/// Extended-B and the halfwidth Hangul forms.
pub const HANGUL_UNICODE_RANGE: &str =
    "U+1100-11FF, U+3130-318F, U+A960-A97F, U+AC00-D7AF, U+D7B0-D7FF, U+FFA0-FFDC";

/// One face of an installed font family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontFace {
    pub postscript_name: String,
    /// CSS weight (100–900).
    pub weight: u16,
    pub italic: bool,
}

/// Automatic margin for a viewport of `width` CSS pixels:
/// `max(8, min(8 + 136 × (width − 480) / 1440, 144 + 52 × (width − 1920) / 1920, 196))`.
pub fn automatic_margin(width: f64) -> f64 {
    let linear =
        AUTO_MARGIN_MIN + (width - AUTO_MARGIN_THRESHOLD) * AUTO_MARGIN_RISE / AUTO_MARGIN_RUN;
    let slow = AUTO_MARGIN_AT_SHARE_WIDTH
        + (width - AUTO_MARGIN_SHARE_WIDTH) * AUTO_MARGIN_SLOW_RISE / AUTO_MARGIN_SLOW_RUN;
    linear.min(slow).min(AUTO_MARGIN_MAX).max(AUTO_MARGIN_MIN)
}

/// Builds the stylesheet that applies the page values of a theme and the
/// margins of `settings` on top of the base stylesheet. `values` are the
/// values in use (System has none of its own, STANDARD §8). `korean_faces`
/// lists the faces of the Korean family of the page fonts; it is empty when
/// that family is the system font or is not installed.
pub fn user_stylesheet(
    settings: &Settings,
    values: &ThemeValues,
    korean_faces: &[FontFace],
) -> String {
    let fonts = &values.page_fonts;
    let korean_faces: &[FontFace] = if fonts.korean.is_some() {
        korean_faces
    } else {
        &[]
    };
    let mut css = String::new();

    write_font_faces(&mut css, korean_faces);

    let has_alias = !korean_faces.is_empty();
    let dark = values.page_background.is_dark();
    css.push_str(":root {\n");
    let _ = writeln!(
        css,
        "  --smv-font-body: {};",
        body_font_stack(fonts, has_alias)
    );
    let _ = writeln!(
        css,
        "  --smv-font-mono: {};",
        mono_font_stack(fonts, has_alias)
    );
    let _ = writeln!(css, "  --smv-font-size: {}px;", fonts.size);
    let _ = writeln!(css, "  --smv-line-height: {};", fonts.line_height);
    let _ = writeln!(css, "  --smv-margin: {};", margin_value(settings));
    let _ = writeln!(
        css,
        "  color-scheme: {};",
        if dark { "dark" } else { "light" }
    );
    let _ = writeln!(css, "  --smv-fg: {};", values.page_text.to_hex());
    let _ = writeln!(css, "  --smv-bg: {};", values.page_background.to_hex());
    css.push_str("}\n");

    // Token colors: exactly one theme applies at a time, so rules of one
    // theme never leak into the other. Printing always uses the light theme.
    if dark {
        let _ = writeln!(css, "@media print {{\n{}}}", theme_css(CodeTheme::Light));
        let _ = writeln!(css, "@media screen {{\n{}}}", theme_css(CodeTheme::Dark));
    } else {
        css.push_str(theme_css(CodeTheme::Light));
    }

    let _ = writeln!(
        css,
        "@media print {{\n  :root {{ color-scheme: light; --smv-fg: #000000; --smv-bg: #ffffff; --smv-margin: 0px; }}\n}}"
    );
    css
}

fn margin_value(settings: &Settings) -> String {
    match settings.margin_mode {
        MarginMode::Automatic => format!(
            "max({AUTO_MARGIN_MIN}px, min({AUTO_MARGIN_MIN}px + (100vw - {AUTO_MARGIN_THRESHOLD}px) * {AUTO_MARGIN_RISE} / {AUTO_MARGIN_RUN}, {AUTO_MARGIN_AT_SHARE_WIDTH}px + (100vw - {AUTO_MARGIN_SHARE_WIDTH}px) * {AUTO_MARGIN_SLOW_RISE} / {AUTO_MARGIN_SLOW_RUN}, {AUTO_MARGIN_MAX}px))"
        ),
        MarginMode::Fixed => format!(
            "min({}px, {}vw)",
            settings.fixed_margin,
            FIXED_MARGIN_MAX_RATIO * 100.0
        ),
    }
}

fn write_font_faces(css: &mut String, faces: &[FontFace]) {
    let mut seen: Vec<(u16, bool)> = Vec::new();
    for face in faces {
        if seen.contains(&(face.weight, face.italic)) {
            continue;
        }
        seen.push((face.weight, face.italic));
        let _ = writeln!(
            css,
            "@font-face {{ font-family: {}; src: local({}); font-weight: {}; font-style: {}; unicode-range: {}; }}",
            css_string(KOREAN_FAMILY_ALIAS),
            css_string(&face.postscript_name),
            face.weight,
            if face.italic { "italic" } else { "normal" },
            HANGUL_UNICODE_RANGE,
        );
    }
}

/// Font stack for body text (STANDARD §7.1).
fn body_font_stack(set: &PageFonts, has_korean_alias: bool) -> String {
    let mut stack = Vec::new();
    if has_korean_alias {
        stack.push(css_string(KOREAN_FAMILY_ALIAS));
    }
    match &set.latin {
        Some(family) => stack.push(css_string(family)),
        None => stack.push("-apple-system".to_owned()),
    }
    stack.push(css_string(
        set.korean.as_deref().unwrap_or("Apple SD Gothic Neo"),
    ));
    stack.push("sans-serif".to_owned());
    stack.join(", ")
}

/// Font stack for code (STANDARD §7.1).
fn mono_font_stack(set: &PageFonts, has_korean_alias: bool) -> String {
    let mut stack = Vec::new();
    if let Some(family) = &set.monospace {
        stack.push(css_string(family));
    }
    if has_korean_alias {
        stack.push(css_string(KOREAN_FAMILY_ALIAS));
    }
    stack.extend(["ui-monospace", "Menlo"].map(str::to_owned));
    if let Some(family) = &set.korean {
        stack.push(css_string(family));
    }
    stack.push("monospace".to_owned());
    stack.join(", ")
}

/// Quotes a value as a CSS string. `<` is escaped as well so the result can
/// never close the surrounding `<style>` element.
fn css_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '<' => out.push_str("\\3C "),
            '\n' | '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Rgb;

    fn faces() -> Vec<FontFace> {
        vec![
            FontFace {
                postscript_name: "NanumGothic".into(),
                weight: 400,
                italic: false,
            },
            FontFace {
                postscript_name: "NanumGothicBold".into(),
                weight: 700,
                italic: false,
            },
            FontFace {
                postscript_name: "NanumGothicDup".into(),
                weight: 700,
                italic: false,
            },
        ]
    }

    fn custom_fonts() -> ThemeValues {
        let mut values = ThemeValues::light();
        values.page_fonts = PageFonts {
            latin: Some("Georgia".into()),
            korean: Some("Nanum Gothic".into()),
            monospace: Some("D2Coding".into()),
            size: 18.0,
            line_height: 1.75,
        };
        values
    }

    #[test]
    fn automatic_margin_formula() {
        assert_eq!(automatic_margin(400.0), 8.0);
        assert_eq!(automatic_margin(480.0), 8.0);
        assert_eq!(automatic_margin(1200.0), 76.0);
        assert_eq!(automatic_margin(1920.0), 144.0);
        assert!((automatic_margin(2560.0) - 161.333).abs() < 0.001);
        assert_eq!(automatic_margin(3840.0), 196.0);
        assert_eq!(automatic_margin(5120.0), 196.0);
    }

    #[test]
    fn default_light_uses_the_default_page_fonts_and_colors() {
        let asgn = [FontFace {
            postscript_name: "AppleSDGothicNeo-Regular".into(),
            weight: 400,
            italic: false,
        }];
        let css = user_stylesheet(&Settings::default(), &ThemeValues::light(), &asgn);
        assert!(
            css.contains("src: local(\"AppleSDGothicNeo-Regular\")"),
            "{css}"
        );
        assert!(css.contains(
            "--smv-font-body: \"smv-korean\", -apple-system, \"Apple SD Gothic Neo\", sans-serif;"
        ));
        assert!(css.contains(
            "--smv-font-mono: \"smv-korean\", ui-monospace, Menlo, \"Apple SD Gothic Neo\", monospace;"
        ));
        assert!(css.contains("--smv-font-size: 16px;"));
        assert!(css.contains("--smv-line-height: 1.6;"));
        assert!(css.contains(
            "--smv-margin: max(8px, min(8px + (100vw - 480px) * 136 / 1440, 144px + (100vw - 1920px) * 52 / 1920, 196px));"
        ));
        assert!(css.contains("color-scheme: light;"));
        assert!(css.contains("--smv-fg: #1f2328;"));
        assert!(css.contains("--smv-bg: #ffffff;"));
        assert!(!css.contains("prefers-color-scheme"));
        assert!(!css.contains("@media screen"));
    }

    #[test]
    fn default_dark_uses_dark_colors_and_tokens() {
        let css = user_stylesheet(&Settings::default(), &ThemeValues::dark(), &[]);
        assert!(css.contains("color-scheme: dark;"));
        assert!(css.contains("--smv-fg: #e6e6e6;"));
        assert!(css.contains("--smv-bg: #1e1e1e;"));
        // Light tokens for print, dark tokens for screen, plus the print overrides.
        assert_eq!(css.matches("@media print {").count(), 2);
        assert!(css.contains("@media screen {"));
    }

    #[test]
    fn missing_korean_faces_fall_back_to_the_family_name() {
        let css = user_stylesheet(&Settings::default(), &ThemeValues::light(), &[]);
        assert!(!css.contains("@font-face"));
        assert!(
            css.contains("--smv-font-body: -apple-system, \"Apple SD Gothic Neo\", sans-serif;")
        );
    }

    #[test]
    fn korean_font_faces_cover_hangul_only() {
        let css = user_stylesheet(&Settings::default(), &custom_fonts(), &faces());
        assert_eq!(css.matches("@font-face").count(), 2, "{css}");
        assert!(
            css.contains("src: local(\"NanumGothicBold\"); font-weight: 700; font-style: normal;")
        );
        assert!(css.contains(&format!("unicode-range: {HANGUL_UNICODE_RANGE};")));
        assert!(css.contains(
            "--smv-font-body: \"smv-korean\", \"Georgia\", \"Nanum Gothic\", sans-serif;"
        ));
        assert!(css.contains(
            "--smv-font-mono: \"D2Coding\", \"smv-korean\", ui-monospace, Menlo, \"Nanum Gothic\", monospace;"
        ));
        assert!(css.contains("--smv-font-size: 18px;"));
        assert!(css.contains("--smv-line-height: 1.75;"));
    }

    #[test]
    fn changed_colors_pick_scheme_by_background() {
        // A dark page counts as dark in any theme, also in Light.
        let mut values = ThemeValues::light();
        values.page_text = Rgb::new(0xdd, 0xdd, 0xdd);
        values.page_background = Rgb::new(0x10, 0x10, 0x10);
        let dark = user_stylesheet(&Settings::default(), &values, &[]);
        assert!(dark.contains("color-scheme: dark;"));
        assert!(dark.contains("--smv-fg: #dddddd;"));
        assert!(dark.contains("--smv-bg: #101010;"));
        assert_eq!(dark.matches("@media print {").count(), 2);
        assert!(dark.contains("@media screen {"));

        values.page_background = Rgb::new(0xf4, 0xec, 0xd8);
        let light = user_stylesheet(&Settings::default(), &values, &[]);
        assert!(light.contains("color-scheme: light;"));
        assert!(!light.contains("@media screen"));
        assert_eq!(light.matches("@media print {").count(), 1);
    }

    #[test]
    fn fixed_margin_is_capped() {
        let settings = Settings {
            margin_mode: MarginMode::Fixed,
            fixed_margin: 96.0,
            ..Settings::default()
        };
        assert!(
            user_stylesheet(&settings, &ThemeValues::light(), &[])
                .contains("--smv-margin: min(96px, 25vw);")
        );
    }

    #[test]
    fn print_uses_black_on_white() {
        let css = user_stylesheet(&Settings::default(), &ThemeValues::dark(), &[]);
        assert!(css.contains("@media print"));
        assert!(css.contains("--smv-fg: #000000; --smv-bg: #ffffff; --smv-margin: 0px;"));
    }

    #[test]
    fn css_strings_are_escaped() {
        assert_eq!(css_string("a\"b\\c</style>"), "\"a\\\"b\\\\c\\3C /style>\"");
    }
}
