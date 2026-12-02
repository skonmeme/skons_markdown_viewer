//! Filtering of the Settings window by the text in its search field
//! (STANDARD §9.1).

/// A row of the Settings window as seen by the search.
pub struct Row<'a> {
    /// The label in front of the row, such as "Font size:".
    pub label: &'a str,
    /// Names of the options of the row, such as the titles of its radio
    /// buttons.
    pub options: &'a [&'a str],
    /// Whether the row belongs to the row above it and is shown with it.
    pub attached: bool,
    /// Whether the settings hide the row, for example the rows of the Theme
    /// group while System is chosen. A hidden row is never shown.
    pub hidden: bool,
}

/// A group of rows under a title.
pub struct Group<'a> {
    pub title: &'a str,
    pub rows: &'a [Row<'a>],
}

/// For each group, whether each of its rows is shown for `text`, ignoring
/// case. All rows of a group are shown when its title contains the text;
/// otherwise a row is shown when its label or one of its option names does.
/// An empty text shows everything. Rows hidden by the settings are never
/// shown. A group is shown when any row is.
pub fn visible_rows(text: &str, groups: &[Group]) -> Vec<Vec<bool>> {
    let needle = text.trim().to_lowercase();
    let contains = |haystack: &str| haystack.to_lowercase().contains(&needle);
    groups
        .iter()
        .map(|group| {
            let whole_group = needle.is_empty() || contains(group.title);
            let mut owner = false;
            group
                .rows
                .iter()
                .map(|row| {
                    if !row.attached {
                        owner = whole_group
                            || contains(row.label)
                            || row.options.iter().any(|o| contains(o));
                    }
                    owner && !row.hidden
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(label: &'static str, options: &'static [&'static str]) -> Row<'static> {
        Row {
            label,
            options,
            attached: false,
            hidden: false,
        }
    }

    fn theme_rows(hidden: bool) -> Vec<Row<'static>> {
        let mut rows = vec![
            row("Theme:", &["Light", "Dark", "System", "Custom"]),
            row("Page colors:", &["Text", "Background"]),
            row("Window colors:", &["Text", "Background"]),
            Row {
                attached: true,
                ..row("", &[])
            },
        ];
        for row in &mut rows[1..] {
            row.hidden = hidden;
        }
        rows
    }

    fn ai_rows() -> Vec<Row<'static>> {
        vec![
            row(
                "Model:",
                &["Apple Foundation Model (on this Mac)", "External LLM"],
            ),
            Row {
                attached: true,
                ..row("", &[])
            },
            row("URL:", &[]),
        ]
    }

    fn visible(text: &str, theme_hidden: bool) -> Vec<Vec<bool>> {
        let theme = theme_rows(theme_hidden);
        let ai = ai_rows();
        visible_rows(
            text,
            &[
                Group {
                    title: "Theme",
                    rows: &theme,
                },
                Group {
                    title: "AI",
                    rows: &ai,
                },
            ],
        )
    }

    #[test]
    fn empty_text_shows_everything() {
        assert_eq!(visible("  ", false), vec![vec![true; 4], vec![true; 3]]);
    }

    #[test]
    fn group_titles_show_whole_groups() {
        assert_eq!(visible("THEME", false), vec![vec![true; 4], vec![false; 3]]);
    }

    #[test]
    fn labels_and_options_ignoring_case() {
        assert_eq!(
            visible("background", false),
            vec![vec![false, true, true, true], vec![false; 3]]
        );
        assert_eq!(
            visible("dark", false),
            vec![vec![true, false, false, false], vec![false; 3]]
        );
        assert_eq!(
            visible("page", false),
            vec![vec![false, true, false, false], vec![false; 3]]
        );
        // "llm" matches an option of the Model row and its attached row.
        assert_eq!(
            visible("llm", false),
            vec![vec![false; 4], vec![true, true, false]]
        );
        assert_eq!(
            visible("url", false),
            vec![vec![false; 4], vec![false, false, true]]
        );
    }

    #[test]
    fn hidden_rows_stay_hidden() {
        assert_eq!(
            visible("", true),
            vec![vec![true, false, false, false], vec![true; 3]]
        );
        assert_eq!(
            visible("theme", true),
            vec![vec![true, false, false, false], vec![false; 3]]
        );
        assert_eq!(
            visible("background", true),
            vec![vec![false; 4], vec![false; 3]]
        );
    }

    #[test]
    fn nothing_matches() {
        let rows = visible("zzz", false);
        assert!(rows.iter().flatten().all(|shown| !shown));
    }
}
