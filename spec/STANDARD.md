# skon's Markdown Viewer — Standard

## 1. About this document

1. This document is the only specification of skon's Markdown Viewer. If any other document conflicts with it, this document is correct.
2. It contains text and figures that help understanding. Supplementary files are kept in `spec/STANDARD/`.
3. It is written in English only, to avoid confusion between languages.
4. It is updated only through specification requests (§11.3).

## 2. Product

| Item | Value |
|---|---|
| Display name | skon's Markdown Viewer |
| App name | MarkdownViewer |
| Bundle file name | `MarkdownViewer.app` |
| Bundle identifier | `io.github.skonmeme.markdownviewer` |

- "skon" is always written in lowercase, also at the start of a sentence.
- The display name is shown wherever macOS shows the app to users: Finder, Launchpad, the Dock, the menu bar, the About panel and the installer.
- The app name is used for the bundle file and the package files (§10).

### 2.1 App icon

The app icon is an Icon Composer document (`.icon`) in the Liquid Glass icon format of macOS 26 (Figure 1). On its 1024 pt canvas it has four parts:

- **Background**: light gray (automatic gradient `extended-srgb:0.95,0.95,0.97`).
- **Badge**: a rectangle with a semicircle on each end, 880 × 440 pt, centered. It is colorless clear glass (white fill with alpha 0.05, translucency 0.92) with Icon Composer refraction of strength 0.15 and depth 0.1.
- **Mark**: the Markdown mark M↓ without its frame, 520 pt wide, centered on the badge. It is an opaque layer, not glass, and is black in the light appearance and white in the dark appearance.
- **Lettering**: "skon's" in lowercase round strokes drawn for the icon (not set in a font), with a stroke width of 26 pt, deep blue `#0033aa` at 50 % opacity, rising 15° to the right. It is about two thirds of the badge size and placed at the upper left, so that its lower part lies on the upper rim of the badge and is bent by the refraction.

![Figure 1. App icon in the light and dark appearance](STANDARD/app-icon.png)

## 3. Target environment

- macOS 26 or later.
- Macs with Apple silicon only.

## 4. Basic viewer features

### 4.1 Documents

- The app opens Markdown files with the extensions `.md`, `.markdown`, `.mdown`, `.mkd`, `.mkdn`, `.mdwn`, `.mdtxt` and `.mdtext`.
- A document can be opened by double-clicking it or using Open With in Finder, by dropping it on the app icon or on a document window, with File > Open…, with File > Open Recent, and by passing its path as a command-line argument to the app's executable.
- Opening a document that is already open brings its window to the front.
- Each document is shown in its own window. Windows can be combined into tabs with the standard macOS window tabs.
- The window title shows the file name.
- When the app is started or activated while no document is open, it shows the Open panel.

### 4.2 Rendering

- Markdown syntax: CommonMark with the GitHub Flavored Markdown extensions (tables, task lists, strikethrough, autolinks), footnotes, and GitHub alerts (`> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, `> [!CAUTION]`).
- Every heading can be the target of a link (`#heading`).
- YAML front matter at the start of a document is not shown as normal text; it is shown as a collapsed block that can be expanded.
- Fenced code blocks that name a language are syntax highlighted.
- HTML inside a document is displayed. Scripts in a document never run.
- Images given by a relative path, an absolute path or an `http`/`https` URL are displayed.
- The look of the page follows GitHub's Markdown style.

### 4.3 Links

- A link to an anchor in the same document scrolls to its target.
- A link to another Markdown file opens that file in the app. A link to any other local file opens it with its default application.
- Any other link (`http`, `https`, `mailto`, …) opens with the default application.

### 4.4 Live reload

- When the file of an open document changes on disk, the document is updated automatically and keeps its scroll position. Editors that save by replacing the file are supported.
- If the file is deleted, the last content stays on screen.

### 4.5 Other features

- Zoom: View > Zoom In, Zoom Out and Actual Size change the size of the page between 50 % and 300 %.
- Printing: File > Print… prints the document. Printed pages always use dark text on a white background.
- Text in a document can be selected and copied.
- The page and the windows of the app follow the light or dark appearance of macOS only when the theme is System (§8).

## 5. Margins

The page shows the document text between a left and a right margin of the same width (Figure 3).

### 5.1 Automatic margins

Automatic margins are the default. The margin `M` on each side depends on the width `W` of the page, both in points at 100 % zoom. Points are the unit in which macOS measures the screen, not the pixels of the display: on a display used at 2×, a width of 3840 pixels is 1920 pt.

```
M(W) = 8                                W ≤ 480
M(W) = 8 + 136 × (W − 480) / 1440       480 ≤ W ≤ 1920
M(W) = 144 + 52 × (W − 1920) / 1920     1920 ≤ W ≤ 3840
M(W) = 196                              W ≥ 3840
```

As a single formula, `M(W) = max(8, min(8 + 136 × (W − 480) / 1440, 144 + 52 × (W − 1920) / 1920, 196))`.

A narrow page (up to 480 pt wide) keeps a margin of 8 pt on each side. From there the margin grows linearly with the width until, at 1920 pt, both margins together take 15 % of the width (144 pt each). From 1920 pt the margin grows linearly but more slowly and reaches 196 pt at 3840 pt. Wider pages keep a margin of 196 pt, the largest automatic margin (Figure 2).

| Page width `W` | Margin `M` | Both margins / `W` | Text width |
|---:|---:|---:|---:|
| 480 | 8 | 3.3 % | 464 |
| 800 | 38 | 9.6 % | 724 |
| 1024 | 59 | 11.6 % | 905 |
| 1440 | 99 | 13.7 % | 1243 |
| 1920 | 144 | 15 % | 1632 |
| 2560 | 161 | 12.6 % | 2237 |
| 3840 | 196 | 10.2 % | 3448 |
| 5120 | 196 | 7.7 % | 4728 |

![Figure 2. Automatic margin as a function of the page width](STANDARD/auto-margin.svg)

### 5.2 Manual margins

- The user can replace the automatic margin with a fixed margin between 0 and 480 pt (§9.1).
- A fixed margin is never larger than 25 % of the page width, so the text always keeps at least half of the width.
- View > Increase Margins (⌥⌘+) and View > Decrease Margins (⌥⌘−) change the margin by 16 pt, starting from the margin currently shown, and switch to a fixed margin. View > Automatic Margins (⌥⌘0) switches back to automatic margins.

## 6. Search

![Figure 3. Document window with the find bar](STANDARD/window-layout.svg)

### 6.1 Find bar

- Edit > Find > Find… (⌘F) shows the find bar at the top of the window (Figure 3). It contains a search field, Previous and Next buttons, a match counter, a Match Case option and a Done button.
- The search field can hold a mode token in front of the query (§6.3).
- Match Case can be used only in keyword search. In the other modes it is dimmed and cannot be changed.
- All matches are highlighted. The current match is highlighted in a stronger color and scrolled into view. A match inside a collapsed section opens that section.
- The counter shows the position of the current match and the number of matches ("3 of 12"), or "Not found". In regular expression search and AI search it can also show "Invalid pattern", "Searching…" and "AI unavailable" (§6.5, §6.6).
- Return and ⌘G go to the next match; Shift-Return and ⇧⌘G go to the previous match. The search wraps around at the end and the start of the document.
- Edit > Find > Use Selection for Find (⌘E) searches for the selected text in the current mode and keeps the token. It searches at once in every mode.
- Esc and Done close the find bar and remove the highlights. The current match becomes the text selection.
- If the document is reloaded (§4.4) while the find bar is open, the search is repeated on the new content. An AI search that is still running is stopped and started again.

### 6.2 Search modes

| Mode | Command | Token | Matches | Case | Search starts |
|---|---|---|---|---|---|
| Keyword | `/key` | `key` | The query as literal text (§6.4) | Ignored unless Match Case is on | While the user types |
| Regular expression | `/match` | `match` | The query as a regular expression (§6.5) | Ignored | With Return |
| Regular expression | `/case` | `case` | The query as a regular expression (§6.5) | Matched | With Return |
| AI | `/ai` | `ai` | Blocks related to the meaning of the query (§6.6) | — | With Return |

- Without a token, the search is a keyword search. No setting changes this, and the search field does not show it.
- In the modes that start with Return, ⌘G and the Previous and Next buttons also start the search when the query has changed since the last search. Otherwise they move to the next or previous match, as in keyword search.

### 6.3 Mode tokens

- When a command is typed at the start of the search field and followed by Space, it turns into a token: the command name without the slash, in a rounded box with a border and a background (Figure 3). The mode of the token is used while the token is there.
- Commands are recognized regardless of case (`/AI` works), only at the start of the field and only while the field has no token. The field holds at most one token. A command typed after a token, and a word that is not one of the four commands (for example `/foo`), are searched as ordinary text.
- Delete right after the token removes it. The clear button of the search field removes the token and the text.
- When the token is removed, the text after it stays and is searched again as a keyword search.
- The token and the text are kept when the find bar is closed and opened again. ⌘F selects only the text after the token.
- Without a token, the search field looks as before, with the placeholder "Find".

### 6.4 Keyword search

- The query is matched as literal text, ignoring case unless Match Case is on.
- A match can cover text with different styles inside one block, but never text from different blocks (paragraphs, list items, table cells, …). A space in the query matches any white space.

### 6.5 Regular expression search

- The query is a JavaScript regular expression in Unicode mode. `/match` ignores case; `/case` matches it.
- A match never covers text from different blocks. `^` and `$` match at the start and the end of a block.
- All white space in the document counts as a space, so a space in the expression matches any white space, as in keyword search.
- Matches of length zero (for example `x*` matching empty text) are not counted.
- If the expression is not valid, the counter shows "Invalid pattern" and nothing is highlighted.

### 6.6 AI search

AI search finds the blocks (§6.4) of the document that are related to the meaning of the query, even when they do not contain its words.

**Models.** The model is chosen in the AI settings (§9.1).

- **Apple Foundation Model (on this Mac)** is the default. It is the on-device model of the Foundation Models framework (`SystemLanguageModel.default`) and works on macOS 26 and later when Apple Intelligence is turned on. On macOS 26 it is the 2025 model with a context window of 4,096 tokens, so AI search is slower and less accurate there than on macOS 27. The document never leaves the Mac.
- **External LLM** is a server that offers the OpenAI-compatible Chat Completions API. The app sends a `POST` request to the URL, which is the full address of the endpoint (`http` or `https`). The model name is sent as `model`, and an API key that is not empty is sent in the header `Authorization: Bearer <API key>`. The text of the document being searched and the query are sent to the URL.
- Each model option of an external LLM becomes a member of the request body. A value that reads as JSON (a number, `true`, `false`, `null`, a quoted string, an array or an object) is sent as that value; any other value is sent as a string. For example, `temperature` and `0` give `"temperature": 0`, and `reasoning_effort` and `low` give `"reasoning_effort": "low"`. Rows with an empty key are ignored, the last of several rows with the same key wins, and options cannot replace `model` or `messages`.

**Method.**

- AI search uses no embeddings, no index and no database, and it stores nothing about the document or the results.
- Each block is given to the model with the headings it belongs to (for example "Installation > macOS"). The blocks are sent in batches, each together with the query, and the model returns the blocks that are related to the query.
- Batches are split between blocks. When a batch is more than half full and a heading comes, the heading starts a new batch. Batches do not overlap. A block longer than one batch is cut into pieces that overlap by 256 tokens, and the block is a result when any of its pieces is related. These rules are the same for both models.
- A batch for Apple Foundation Model fills the context window that the model reports, less room for the instructions and the answer. A batch for an external LLM fills 80 % of the maximum tokens set in the AI settings. For an external LLM the app estimates tokens from the text: one token for each Chinese, Japanese or Korean character and one token for every four other characters.

**Searching.**

- The search starts with Return (§6.2). While it runs, the counter shows "Searching…"; when there are several batches it also shows how many of them are done, as in "Searching… 2/5". Results are highlighted as they are found. Editing the query, removing the token or closing the find bar stops the search.
- Each result is a whole block that the model chose, highlighted like a match. The results are in document order, and moving between them works as in keyword search (§6.1).
- A request to an external LLM fails if no answer comes within 5 minutes.

**When AI search cannot be used.**

- The `ai` token can be made even then. The search shows "AI unavailable" in the counter and highlights nothing. Pointing at the counter shows the reason:
  - Apple Foundation Model: Apple Intelligence is turned off, the Mac does not support it, or the model is not ready.
  - External LLM: the URL is empty, the server cannot be reached, authentication failed, the rate limit was reached, or the request timed out.
- If the model cannot handle some batches, for example because of an unsupported language or a refusal by its safety rules, only the results of the other batches are shown. If every batch fails, the counter shows "AI unavailable".

## 7. Fonts

### 7.1 Latin and Korean fonts

- Korean text and Latin text use separately chosen fonts.
- The Korean font is used for Hangul: the Unicode blocks Hangul Jamo (U+1100–U+11FF), Hangul Compatibility Jamo (U+3130–U+318F), Hangul Jamo Extended-A (U+A960–U+A97F), Hangul Syllables (U+AC00–U+D7AF), Hangul Jamo Extended-B (U+D7B0–U+D7FF) and the halfwidth Hangul forms (U+FFA0–U+FFDC).
- The Latin font is used for English text and for every other character that is not Hangul.
- Code uses a monospaced font. Hangul in code uses the monospaced font if that font contains Hangul, and the Korean font otherwise.

### 7.2 Page fonts

- The page fonts are a Latin font, a Korean font, a monospaced font, a font size (8–48 pt) and a line height (1.0–2.5 times the font size). Each theme has its own page fonts (§8).
- Each font list offers "System Font" and the installed font families. The Korean list contains only families that include Hangul; the monospaced list contains only fixed-pitch families.

## 8. Theme

The theme sets the colors and the fonts of the page and of the windows of the app. The themes are Light, Dark, System and Custom; System is the default.

- Light, Dark and Custom each have these values, and the user can change all of them:
  - the page text color and the page background color;
  - the page fonts (§7.2);
  - the window text color and the window background color;
  - the window font: a typeface, chosen from the same list as the Latin font, and a size from 10 to 16 pt in steps of 1 pt.
- The values of Light, Dark and Custom are used whatever the appearance of macOS is.
- System has no values of its own. While macOS uses the light appearance it uses the values of Light, and while macOS uses the dark appearance it uses the values of Dark. It changes when the appearance of macOS changes.
- Light and Dark have the default values below, and Reset returns all values of the chosen theme to them (§9.1). Custom has no default values.

| Value | Light | Dark |
|---|---|---|
| Page text color | `#1f2328` | `#e6e6e6` |
| Page background color | `#ffffff` | `#1e1e1e` |
| Window text color | `#1f2328` | `#e6e6e6` |
| Window background color | `#ececec` | `#323232` |

The default page fonts of Light and Dark are the system font for Latin text, Apple SD Gothic Neo for Korean text and the system monospaced font for code, with a font size of 16 pt and a line height of 1.6. Their default window font is the system font at 13 pt.

**Page.**

- The other colors of the page (links, borders, code backgrounds, syntax highlighting) are derived from the page text color and the page background color so that they stay readable. A background counts as dark when its relative luminance is below 0.18.
- Printing uses the page fonts shown on the screen. Printed pages always use dark text on a white background (§4.5).

**Windows.**

- The theme applies to every window of the app.
- The app draws these parts with the window colors and the window font:
  - the title bars of document windows, the Help window and the Settings window: their background and their title, which is bold;
  - the find bar: its background, the match counter and the mode token. The title of Match Case also uses the window text color;
  - the Settings window: the backgrounds of the sidebar and the list, the group titles, which are bold, the labels and the names of the sidebar items. Here the window font is used at 13 pt, whatever its size.
- macOS does not let an app choose the color of a window title, so the app hides the title drawn by macOS and draws the title itself.
- The other parts of the windows use the system font, and the dark appearance of macOS when the window background color is dark (relative luminance below 0.18) or the light appearance otherwise. These parts are the window tab bar, standard controls (buttons, pop-up buttons, text fields, search fields, sliders and color wells), system windows (the Open panel, the About panel, alerts and the color panel) and menus.
- With the default values the window background differs from the page background, so the window frame and the page can be told apart. The app does not prevent the user from choosing colors that make them alike.
- The menu bar, the Dock and the app icon (§2.1) follow macOS.

## 9. Settings and menus

### 9.1 Settings window

App menu > Settings… (⌘,) opens the Settings window. Its sidebar has a search field and the items Theme, Margins and AI. All settings are shown in one list next to the sidebar, in three groups with these titles:

- Theme: theme, page colors, page fonts, window colors, window font, Reset (§7.2, §8).
- Margins: Automatic or Fixed, fixed margin (§5).
- AI: model, and the URL, model name, model options, API key and maximum tokens of an external LLM (§6.6).

Window and sidebar:

- The Settings window first opens at 560 × 580 pt. After that it opens with the size and position the user last gave it. It cannot be made narrower than 560 pt.
- Each sidebar item has an icon to the left of its name: Theme `paintpalette`, Margins `arrow.left.and.right` and AI `sparkles` (SF Symbols).
- When the window is narrower than 700 pt, the sidebar becomes narrow and shows only the icons; pointing at an icon shows the name of its item. A magnifying glass takes the place of the search field. At 700 pt or more, the sidebar shows the search field and the icons with their names.
- Clicking the magnifying glass widens the sidebar over the list, which stays where it is, and shows the search field, ready for typing. The widened sidebar looks like the sidebar of a wide window. It becomes narrow again when an item is chosen, when Esc is pressed or when the user clicks outside it. The text in the search field stays and keeps filtering the list; while there is text, the magnifying glass is shown in the accent color.
- If the window is made 700 pt or wider while the sidebar is widened, the sidebar becomes the sidebar of a wide window and no longer covers the list.

Navigation and search:

- Choosing an item in the sidebar scrolls the list so that the title of its group is at the top. When the list is scrolled, the sidebar selects the group at the top. The list scrolls when it is taller than the window.
- Text in the search field filters the list, ignoring case. A setting is shown when its label or the name of one of its options contains the text; all settings of a group are shown when the group title contains it. Only groups with settings shown appear, in the list and in the sidebar. When nothing matches, the list shows "No Results". An empty search field shows all settings. Settings that the chosen theme hides (see the Theme group) are not shown by the search either.

The Theme group:

- Theme: radio buttons Light, Dark, System and Custom in one row, in this order. The default is System.
- For Light, Dark and Custom the group also shows these rows. They show the values of the chosen theme, and changing them changes that theme.
  - Page colors: color wells named Text and Background for the page text color and the page background color.
  - Latin font, Korean font, Monospace font, Font size and Line height: the page fonts (§7.2).
  - Window colors: color wells named Text and Background for the window text color and the window background color.
  - Window font: the typeface and the size of the window font.
- Reset, below these rows, is shown only for Light and Dark. It returns all values of the chosen theme to its default values (§8).
- For System only the Theme row is shown.

The AI group:

- Model: radio buttons "Apple Foundation Model (on this Mac)" and "External LLM". The default is Apple Foundation Model (on this Mac). Below them the group shows the state of the chosen model, for example "Apple Intelligence is turned off."
- URL, Model name, Model options, API key and Max tokens can be edited only when External LLM is chosen. URL, Model name, Model options and API key are empty at first.
- Model options are rows of a key field and a value field. The + button adds a row and the − button removes one.
- API key is shown as `*` characters; a toggle shows it as text.
- Max tokens is the largest number of tokens the external LLM reads at once. It is set with a slider whose steps are 8K, 16K, 32K, 64K, 128K, 256K, 512K and 1M (K = 1,024), or typed into a field that accepts 1,024 to 2,000,000. The default is 32K.
- Choosing External LLM asks for confirmation: "AI search will send the text of the document you search and your query to the server set below." Use confirms the choice; Cancel keeps the previous one. While External LLM is chosen, the group shows the same notice.
- No setting turns AI search on or off. It is used only through the `ai` token (§6.2).

Changes apply immediately to every open document and are kept after the app quits; this includes the API key. The zoom level (§4.5) is also shared by all windows and kept.

### 9.2 Menus and keyboard shortcuts

| Menu | Items |
|---|---|
| skon's Markdown Viewer | About skon's Markdown Viewer · Settings… ⌘, · Services · Hide skon's Markdown Viewer ⌘H · Hide Others ⌥⌘H · Show All · Quit skon's Markdown Viewer ⌘Q |
| File | Open… ⌘O · Open Recent · Close ⌘W · Reload ⌘R · Page Setup… ⇧⌘P · Print… ⌘P |
| Edit | Undo ⌘Z · Redo ⇧⌘Z · Cut ⌘X · Copy ⌘C · Paste ⌘V · Select All ⌘A · Find (Find… ⌘F · Find Next ⌘G · Find Previous ⇧⌘G · Use Selection for Find ⌘E) |
| View | Actual Size ⌘0 · Zoom In ⌘+ · Zoom Out ⌘− · Increase Margins ⌥⌘+ · Decrease Margins ⌥⌘− · Automatic Margins ⌥⌘0 · Enter Full Screen ⌃⌘F |
| Window | Minimize ⌘M · Zoom · Bring All to Front |
| Help | skon's Markdown Viewer Help |

Reload (⌘R) reads the file again even when no change was detected.

Help > skon's Markdown Viewer Help opens the usage guide in a viewer window. The usage guide is a Markdown document bundled with the app that explains only how to use the app. It exists in Korean and in English; the version matching the system language is shown, and English is shown for any other system language.

## 10. Installation and removal

- The app is installed with the installer package `MarkdownViewer-<version>.pkg`. It installs `MarkdownViewer.app` into `/Applications`, where it is available to all users of the Mac.
- The installer refuses to install on Macs without Apple silicon and on macOS versions earlier than 26.
- The app is removed with the uninstaller package `MarkdownViewer-uninstaller-<version>.pkg`. It quits and deletes the app. It also offers to delete the settings and caches of the user who runs it; this option is selected by default.
- The app is signed with a Developer ID Application certificate and the hardened runtime. Both packages are signed with a Developer ID Installer certificate, notarized by Apple and stapled. Unsigned or unnotarized packages are never released.

## 11. Development

### 11.1 Language

The app is written in Rust. Swift may be used together with Rust only where it is really necessary.

### 11.2 Documents

| Path | Content | Language |
|---|---|---|
| `spec/STANDARD.md` | This specification | English |
| `spec/STANDARD/` | Supplementary files of this specification | English |
| `spec/requests/` | Specification requests that have not been applied yet | Any |
| `spec/merged/` | Applied specification requests | Any |
| `CLAUDE.md` | Instructions that Claude reads at the start of every session; it repeats §11.3 so that Claude always follows it | English |
| `README.md` | Concise installation and usage guide | Korean |
| `doc/ARCHITECTURE.md` | Detailed explanation of how the app works, with figures and videos; supplementary files are kept in `doc/ARCHITECTURE/` | Korean |
| `doc/DEVELOPMENT/` | Topics to discuss during development, one file per topic; a file is deleted when its topic is resolved | Korean |

Documents in `doc/` are written in Korean unless there is a particular reason not to.

### 11.3 Specification requests

![Figure 4. Development and release flow](STANDARD/process.svg)

This document is changed only through specification requests. The requester asks for changes and makes the decisions; Claude carries out the four steps below (Figure 4). `CLAUDE.md` repeats this section so that Claude always knows it (§11.2); if the two differ, this document is correct. No work is done on the `main` and `develop` branches; all work for a request is done on the branch that holds the request.

**Step 1. Managing a specification request**

1. When the requester asks for a request, Claude creates `spec/requests/NNN-title.md` on the branch that is currently checked out. `NNN` is the next three-digit number across `spec/requests/` and `spec/merged/`, and `title` is a short English name.
2. Claude never creates branches. If the current branch is `main` or `develop`, Claude does not create the request and asks the requester to change the branch.
3. A branch may hold several requests when needed.
4. A request has these sections:

| Section | Content |
|---|---|
| Request | The requester's original request, verbatim |
| Decisions | For each decision: its content (concrete values, formulas, behavior), its source (the requester's words, verbatim) and its reason. A proposal by Claude that the requester has not explicitly approved is marked as such. |
| Resulting specification | What this document will contain as a result of the decisions |
| Impact | Changes visible to users, and the sections and figures of this document, source code, tests and documents that change |
| Open questions | Points that have not been decided yet |

5. Whenever a decision is made or changed in the conversation, Claude updates the request at once. Decisions, calculated results and proposals are never kept only in the conversation. When a decision changes, the earlier statement stays and the new one is added.
6. A request is committed only when the requester says so, or at the start of step 2.

**Step 2. Updating this document**

1. Claude updates this document only when the requester explicitly instructs it. If the request still has open questions, Claude asks the requester first.
2. If the request has uncommitted changes, Claude commits the request first. The instruction to update this document also counts as the instruction to commit the request.
3. Every decision of the request is reflected, and nothing unrelated to the decisions is changed.
4. This document is written in English, and its figures in `spec/STANDARD/` are changed to match.
5. If a decision conflicts with another part of this document, Claude stops and asks the requester.

**Step 3. Implementation and follow-up work**

1. Step 3 may start right after the update of this document has been committed. Steps 2 and 3 are never done at the same time.
2. The source code and tests are always made to match this document. If the implementation turns out to need a change of this document, Claude asks the requester and continues only after the answer.
3. `cargo test --workspace` must pass.
4. The documents are brought in line with this document: `README.md`, `doc/ARCHITECTURE.md` and `doc/ARCHITECTURE/`, `doc/DEVELOPMENT/` (a topic to discuss is added, and a resolved topic is deleted), the Help (`packaging/help/`), and `CLAUDE.md` when this section changes.
5. When everything is done, the request is moved to `spec/merged/`.

**Step 4. Commits**

1. A request is committed only as described in step 1.
2. The results of steps 2 and 3 are committed automatically on the working branch if no problem occurs. The commit of step 2 is made before step 3 starts. If the build or a test fails, or a conflict within this document appears, nothing is committed and the requester is told.
3. Commits are made only on the working branch. Pushing, merging into `develop` and pull requests to `main` happen only when the requester instructs them (§11.4).
4. Before a pull request from the working branch to `develop` is created, the version is raised on the working branch and committed. The version has the form `major.minor.patch` and is kept in `[workspace.package] version` of `Cargo.toml`.
   - Unless the requester says otherwise, the patch number is raised by 1.
   - When the requester asks for a minor or major increase, that number is raised instead. Raising the minor number resets the patch number to 0; raising the major number resets the minor and patch numbers to 0.
   - A pull request from `develop` to `main` does not raise the version; the release uses the version on `develop`.
5. Commit messages have this form:

| Work | Commit message |
|---|---|
| Adding a request | `spec: add request NNN-title` |
| Updating a request | `spec: <change> to request NNN-title`, for example `spec: add decisions to request 002-package` |
| Updating this document | `spec: update STANDARD.md from request NNN-title` |
| Implementation | `Implement STANDARD from request NNN-title` |
| Documents | `docs: <change>` |
| Moving a request | `spec: move request NNN-title to merged` |
| Raising the version | `Raise the version to X.Y.Z` |

### 11.4 Branches and releases

- Development takes place on the `develop` branch.
- Before a release, the packages are tested locally:
  1. Signed and notarized installer and uninstaller packages are built on the developer's Mac. Signing uses the Developer ID certificates in the keychain; notarization uses notarytool credentials stored in the keychain.
  2. The installer package installs the app into `/Applications`, where its features are checked and Gatekeeper must accept it.
  3. The uninstaller package must remove it completely.
- When a pull request is merged into `main`, the GitHub workflow builds, signs and notarizes the app and both packages and publishes a release that contains the two packages (§10). It uses the same certificates as the local build, read from these repository secrets:

| Secret | Content |
|---|---|
| `DEVELOPER_ID_P12` | Base64 of a `.p12` file with the Developer ID Application and Developer ID Installer identities |
| `DEVELOPER_ID_P12_PASSWORD` | Password of that `.p12` file |
| `NOTARY_ISSUER_ID` | Issuer ID of the App Store Connect API key used for notarization |
| `NOTARY_KEY_ID` | Key ID of that API key |
| `NOTARY_KEY` | Private key (`.p8` contents) of that API key |
