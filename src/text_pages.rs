//! Pages written as files: each `pages/<slug>.toml` in the content directory is one
//! page of the site, at `/<slug>`. Its `type` picks the layout; `cards`, a list of
//! projects under headings, is the only one.
//!
//! A file that is missing, malformed or has nothing to show is no page: its address
//! answers with the site's not-found page (HTTP 404) and the listing leaves it out,
//! so nothing links to a page that isn't there.

use serde::{Deserialize, Serialize};

/// Folder of the page files, inside the content directory (see
/// `gallery::content_dir`).
#[cfg(feature = "ssr")]
const PAGES_DIR: &str = "pages";

/// Addresses the server or the app answers itself, so a page file of that name would
/// never be reached. A new one-segment route or mount belongs here too.
#[cfg(feature = "ssr")]
const RESERVED: [&str; 10] = [
    "about", "contact", "gallery", "os", "images", "content", "readme", "api", "pkg", "healthz",
];

/// A page as the listing shows it: its address, `/<slug>`, and its name.
#[cfg(feature = "ssr")]
#[derive(Clone, Debug, PartialEq)]
pub struct TextPageLink {
    pub slug: String,
    pub title: String,
}

/// A whole page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextPage {
    /// The page's heading: the file's `title`, or its name with dashes as spaces.
    pub title: String,
    pub body: PageBody,
}

/// What is under the page's heading, one variant per `type` a file can have.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PageBody {
    Cards(CardsPage),
}

/// The body of a `cards` page: lists of cards, each under a heading.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CardsPage {
    /// Optional paragraph under the page heading.
    pub intro: Option<String>,
    /// In file order. A loaded page has none without cards.
    pub sections: Vec<Section>,
}

/// A page file as written, whatever its type.
///
/// Unknown keys are rejected rather than ignored, here and in the tables below: in a
/// hand-edited file a typo like `highlight` for `highlights` would otherwise drop data
/// without a trace. The tables below also cross to the browser, as JSON the server
/// wrote in full. The checks and defaults for hand-written files are server-only there,
/// because the browser would carry them in its WASM for nothing.
#[cfg(feature = "ssr")]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PageFile {
    title: Option<String>,
    // A field, not serde's tag for an enum of page types: a tagged enum reads the
    // whole table before it picks the variant, and its errors lose their line numbers.
    #[serde(rename = "type")]
    page_type: PageType,
    intro: Option<String>,
    #[serde(default)]
    sections: Vec<Section>,
}

#[cfg(feature = "ssr")]
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum PageType {
    Cards,
}

/// A heading and the cards under it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", serde(deny_unknown_fields))]
pub struct Section {
    /// The heading's id, from [`CardsPage::with_heading_ids`]. Not a key of the file: one
    /// is rejected like any unknown key.
    #[cfg_attr(feature = "ssr", serde(skip_deserializing))]
    pub id: String,
    pub heading: String,
    /// In file order.
    #[cfg_attr(feature = "ssr", serde(default))]
    pub cards: Vec<Card>,
}

/// One card: a project, or an upstream the deployer contributed to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", serde(deny_unknown_fields))]
pub struct Card {
    /// As [`Section::id`].
    #[cfg_attr(feature = "ssr", serde(skip_deserializing))]
    pub id: String,
    pub name: String,
    /// Where the name links to. Rendered as plain text when unset or blank.
    #[cfg_attr(feature = "ssr", serde(default))]
    pub url: Option<String>,
    /// The project's own site, shown beside the name as its bare domain, so a
    /// card can link both its source (`url`) and where it runs.
    #[cfg_attr(feature = "ssr", serde(default))]
    pub website: Option<String>,
    /// Markdown as written in the file; HTML once `get_text_page` has rendered it
    /// with [`CardsPage::with_summaries_as_html`], which is what the card shows.
    pub summary: String,
    #[cfg_attr(feature = "ssr", serde(default))]
    pub tags: Vec<String>,
    #[cfg_attr(feature = "ssr", serde(default))]
    pub highlights: Vec<Highlight>,
    /// A screenshot shown on the card and opened full screen, as any URL or site path
    /// (such as `/readme/<repo>/card.webp`). No image when unset or blank.
    #[cfg_attr(feature = "ssr", serde(default))]
    pub image: Option<String>,
    /// The screenshot's alt text. Defaults to "<name> screenshot" when unset or blank.
    #[cfg_attr(feature = "ssr", serde(default))]
    pub image_alt: Option<String>,
    /// Draw the card's screenshot inverted (`filter: invert(1) hue-rotate(180deg)`).
    /// For white line art on a transparent background, which then reads black on the
    /// white page; the full-screen viewer shows it as it is, white on its dark
    /// overlay. A normal screenshot would come out as its own negative.
    #[cfg_attr(feature = "ssr", serde(default))]
    pub image_invert: bool,
    /// What the card shows on desktop instead of `image`, as any URL or site path;
    /// full screen, and the full-width card on phones, still use `image`. Lets the
    /// card's file be sized for the desktop slot (so the browser doesn't have to
    /// shrink a large image much, which can alias fine line art) while full screen
    /// gets every pixel. Falls back to `image` when unset or blank. Set alone, it is
    /// the image: shown on the card and opened full screen.
    #[cfg_attr(feature = "ssr", serde(default))]
    pub image_card: Option<String>,
}

/// A link to one notable piece of work, such as a merged PR, under a card.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", serde(deny_unknown_fields))]
pub struct Highlight {
    pub title: String,
    pub url: String,
}

/// Trimmed `s`, or `None` when nothing is left. A blank `url` must not become
/// `href=""`, which renders a link that silently reloads the current page.
fn non_blank(s: &str) -> Option<&str> {
    let trimmed = s.trim();
    (!trimmed.is_empty()).then_some(trimmed)
}

impl CardsPage {
    pub fn intro_text(&self) -> Option<&str> {
        self.intro.as_deref().and_then(non_blank)
    }

    /// The page with every heading given its `id`, for links such as
    /// `/open-source#mesa`.
    ///
    /// An id is the heading or the card's name in lower case, with each run of anything
    /// but ASCII letters and digits turned into one dash, so "Linux kernel: amdgpu" is
    /// `linux-kernel-amdgpu`. One with no ASCII letter or digit gets `card`. An id
    /// already taken, by one of `elsewhere` (the ids of the page's other elements, such
    /// as the stylesheet's `<link>`) or by a heading before it, gets the first free
    /// `-2`, `-3` and so on. Every section comes before any card, so a new card never
    /// takes over a section's link. Renaming a section or a card changes its link.
    ///
    /// On the server, and sent with the page, to keep this code out of the browser's
    /// WASM.
    #[cfg(feature = "ssr")]
    #[must_use]
    pub fn with_heading_ids(mut self, elsewhere: &[&str]) -> Self {
        let mut taken: Vec<String> = elsewhere.iter().map(|id| (*id).to_string()).collect();
        let mut unique = |name: &str| {
            let base = name_id(name);
            let mut id = base.clone();
            let mut n = 2;
            while taken.contains(&id) {
                id = format!("{base}-{n}");
                n += 1;
            }
            taken.push(id.clone());
            id
        };
        for section in &mut self.sections {
            section.id = unique(&section.heading);
        }
        for card in self.cards_mut() {
            card.id = unique(&card.name);
        }
        self
    }

    /// The page with every screenshot address under `/readme/` given its file's
    /// version (`?v=<modification time>`), the file looked up in `readme_dir`.
    ///
    /// The `/readme` mount has browsers check a bare address on every load, so that a
    /// file replaced in place reaches the READMEs that embed it. On this page that
    /// meant a reload drew the text a round trip before the screenshots. A versioned
    /// address is kept for a year instead (`readme_routes` in main.rs), and changes
    /// with the file.
    ///
    /// An address outside `/readme/`, one that leads out of the folder, one the mount
    /// wouldn't serve, and one that names no file in it, such as one with a query of
    /// its own, stay as written.
    #[cfg(feature = "ssr")]
    #[must_use]
    pub fn with_readme_versions(mut self, readme_dir: &std::path::Path) -> Self {
        for card in self.cards_mut() {
            for address in [&mut card.image, &mut card.image_card]
                .into_iter()
                .flatten()
            {
                if let Some(versioned) = readme_versioned(address, readme_dir) {
                    *address = versioned;
                }
            }
        }
        self
    }

    /// The page with every card's `summary` turned from Markdown into the HTML the
    /// card shows (see [`crate::markdown::summary_html`]).
    #[cfg(feature = "ssr")]
    #[must_use]
    pub fn with_summaries_as_html(mut self) -> Self {
        for card in self.cards_mut() {
            card.summary = crate::markdown::summary_html(&card.summary);
        }
        self
    }

    #[cfg(feature = "ssr")]
    fn cards_mut(&mut self) -> impl Iterator<Item = &mut Card> {
        self.sections
            .iter_mut()
            .flat_map(|section| &mut section.cards)
    }
}

/// `address` with its file's version, when it is the `/readme/` address of a file in
/// `readme_dir`. See [`CardsPage::with_readme_versions`].
#[cfg(feature = "ssr")]
fn readme_versioned(address: &str, readme_dir: &std::path::Path) -> Option<String> {
    let address = address.trim();
    let rel = address.strip_prefix("/readme/")?;
    if !crate::readme_assets::is_servable(rel) {
        return None;
    }
    // Decoded and joined the way the file server does it, which refuses `..`.
    let rel = urlencoding::decode(rel).ok()?;
    let mut path = readme_dir.to_path_buf();
    for segment in rel.split('/') {
        match segment {
            "" | "." => {}
            ".." => return None,
            segment => path.push(segment),
        }
    }
    let metadata = std::fs::metadata(path)
        .ok()
        .filter(std::fs::Metadata::is_file)?;
    let version = crate::gallery::file_version(&metadata)?;
    Some(crate::gallery::with_version(
        address.to_string(),
        Some(version),
    ))
}

/// A heading's id before [`CardsPage::with_heading_ids`] makes it unique.
#[cfg(feature = "ssr")]
fn name_id(name: &str) -> String {
    let mut id = String::new();
    // By byte: every byte of a non-ASCII character is a separator.
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() {
            id.push(char::from(byte.to_ascii_lowercase()));
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    if id.ends_with('-') {
        id.pop();
    }
    if id.is_empty() {
        "card".to_string()
    } else {
        id
    }
}

impl Card {
    pub fn link(&self) -> Option<&str> {
        self.url.as_deref().and_then(non_blank)
    }

    /// `(href, label)` for the website link, or `None` when unset or blank. The
    /// label is the URL without its scheme, a leading `www.` or a trailing slash:
    /// `https://www.redextape.com/` reads as `redextape.com`.
    pub fn website(&self) -> Option<(&str, &str)> {
        let href = self.website.as_deref().and_then(non_blank)?;
        let label = href
            .strip_prefix("https://")
            .or_else(|| href.strip_prefix("http://"))
            .unwrap_or(href);
        let label = label.strip_prefix("www.").unwrap_or(label);
        let label = label.strip_suffix('/').unwrap_or(label);
        Some((href, label))
    }

    /// `(src, alt)` for the screenshot, or `None` when neither `image` nor
    /// `image_card` is set. `src` is what full screen opens: `image`, or
    /// `image_card` when that is all there is, so a card file set alone isn't
    /// dropped without a trace. The card shows [`Self::card_src`]. The alt is
    /// `image_alt` when that is set and not blank, else "<name> screenshot".
    pub fn image(&self) -> Option<(&str, String)> {
        let src = self
            .image
            .as_deref()
            .and_then(non_blank)
            .or_else(|| self.image_card.as_deref().and_then(non_blank))?;
        let alt = self.image_alt.as_deref().and_then(non_blank).map_or_else(
            || format!("{} screenshot", self.name.trim()),
            str::to_string,
        );
        Some((src, alt))
    }

    /// What the card shows on desktop, given `src` from [`Self::image`]:
    /// `image_card` when that is set and not blank, else `src` itself.
    pub fn card_src<'a>(&'a self, src: &'a str) -> &'a str {
        self.image_card
            .as_deref()
            .and_then(non_blank)
            .unwrap_or(src)
    }
}

impl Highlight {
    pub fn link(&self) -> Option<&str> {
        non_blank(&self.url)
    }
}

/// Why no page file may have this slug, or `None` when one may.
///
/// A slug can come from a request's address, so this is also what keeps a path such as
/// `../config` from reaching the disk.
#[cfg(feature = "ssr")]
fn slug_problem(slug: &str) -> Option<&'static str> {
    let is_slug = !slug.is_empty()
        && slug
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'));
    if !is_slug {
        Some("a page's file name may only have a-z, 0-9 and dashes before .toml")
    } else if slug.starts_with('-') || slug.ends_with('-') {
        Some("a page's file name may not start or end with a dash")
    } else if RESERVED.contains(&slug) {
        Some("the site uses that address itself")
    } else {
        None
    }
}

/// The problems with page files that the server has logged and that last, by path, each
/// with the file's modification time.
///
/// Every page of the site lists the page files for its nav, so without this every render
/// would log the same problems again. The lock is held only to look at the map, never
/// while a file is read. Two requests that meet a file just as it changes can log a
/// problem twice, but none goes unlogged.
#[cfg(feature = "ssr")]
#[derive(Default)]
struct KnownProblems(std::sync::Mutex<ProblemsByPath>);

#[cfg(feature = "ssr")]
type ProblemsByPath =
    std::collections::HashMap<std::path::PathBuf, (Option<std::time::SystemTime>, String)>;

#[cfg(feature = "ssr")]
static KNOWN_PROBLEMS: std::sync::LazyLock<KnownProblems> =
    std::sync::LazyLock::new(KnownProblems::default);

#[cfg(feature = "ssr")]
impl KnownProblems {
    fn lock(&self) -> std::sync::MutexGuard<'_, ProblemsByPath> {
        // Every change to the map is a single call, so a panic can't leave it half made.
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether to log `problem` with the file at `path`, which was changed at
    /// `modified`: not if the last one there was the same, with the file as it is now.
    /// The answer is yes only once, so whoever gets it has to log the problem.
    fn is_news(
        &self,
        path: &std::path::Path,
        modified: Option<std::time::SystemTime>,
        problem: &str,
    ) -> bool {
        let problem = (modified, problem.to_string());
        let mut known = self.lock();
        if known.get(path) == Some(&problem) {
            return false;
        }
        known.insert(path.to_path_buf(), problem);
        true
    }

    /// Nothing is wrong with the file at `path`, so the next problem there is news.
    fn solved(&self, path: &std::path::Path) {
        self.lock().remove(path);
    }

    /// Forget the files that are gone, which would otherwise add up.
    fn forget_gone(&self) {
        let mut paths: Vec<std::path::PathBuf> = self.lock().keys().cloned().collect();
        // Not `exists`, which says no for a file on a share that is down, and for a link
        // to nothing, which the folder still lists.
        paths.retain(|path| {
            path.symlink_metadata()
                .is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound)
        });
        for path in paths {
            self.solved(&path);
        }
    }
}

/// Log why the file or folder at `path` gives no page, unless the log has it already.
#[cfg(feature = "ssr")]
fn log_hidden(path: &std::path::Path, modified: Option<std::time::SystemTime>, problem: &str) {
    if KNOWN_PROBLEMS.is_news(path, modified, problem) {
        leptos::logging::log!("text page hidden: {}: {problem}", path.display());
    }
}

/// When the file at `path` was last changed, if the system can tell.
#[cfg(feature = "ssr")]
fn modified(path: &std::path::Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path).ok()?.modified().ok()
}

/// Parse the contents of `<slug>.toml`. Sections without cards are left out: a heading
/// with nothing under it has nothing to show.
///
/// The error is the TOML one, for text that is not valid TOML, a missing required
/// field, an unknown `type`, or a key that is not part of the format.
#[cfg(feature = "ssr")]
fn parse_page(slug: &str, text: &str) -> Result<TextPage, toml::de::Error> {
    let file: PageFile = toml::from_str(text)?;
    let title = file.title.as_deref().and_then(non_blank);
    Ok(TextPage {
        title: title.map_or_else(|| slug.replace('-', " "), str::to_string),
        body: match file.page_type {
            PageType::Cards => {
                let mut sections = file.sections;
                sections.retain(|section| !section.cards.is_empty());
                PageBody::Cards(CardsPage {
                    intro: file.intro,
                    sections,
                })
            }
        },
    })
}

/// The pages in `dir`, the content directory, by slug: every file
/// [`load_page_from`] loads.
///
/// A `.toml` file whose name can't be a page's is logged, once (see [`KnownProblems`]);
/// any other file, such as `open-source.toml.example`, is passed over.
#[cfg(feature = "ssr")]
pub fn load_pages_from(dir: &std::path::Path) -> Vec<TextPageLink> {
    KNOWN_PROBLEMS.forget_gone();
    let pages_dir = dir.join(PAGES_DIR);
    if !pages_dir.exists() {
        return Vec::new();
    }
    let files = match std::fs::read_dir(&pages_dir) {
        Ok(files) => files,
        Err(err) => {
            log_hidden(
                &pages_dir,
                modified(&pages_dir),
                &format!("cannot read the folder: {err}"),
            );
            return Vec::new();
        }
    };
    KNOWN_PROBLEMS.solved(&pages_dir);
    let mut pages: Vec<TextPageLink> = files
        .flatten()
        .filter_map(|file| {
            let name = file.file_name();
            let slug = name.to_string_lossy().strip_suffix(".toml")?.to_string();
            if let Some(problem) = slug_problem(&slug) {
                let path = file.path();
                log_hidden(&path, modified(&path), problem);
                return None;
            }
            let title = load_page_from(dir, &slug)?.title;
            Some(TextPageLink { slug, title })
        })
        .collect();
    pages.sort_by(|a, b| a.slug.cmp(&b.slug));
    pages
}

/// The page `slug` in `dir`, the content directory.
///
/// `None` when no page may have that slug, or its file is missing, unreadable,
/// malformed or has no cards. Read and parse failures are logged, once (see
/// [`KnownProblems`]), so a broken file is diagnosable from the server log instead of
/// silently hiding the page.
#[cfg(feature = "ssr")]
pub fn load_page_from(dir: &std::path::Path, slug: &str) -> Option<TextPage> {
    if slug_problem(slug).is_some() {
        return None;
    }
    let path = dir.join(PAGES_DIR).join(format!("{slug}.toml"));
    if !path.exists() {
        return None;
    }
    // Taken before the file is read: if it changes in between, the next request finds
    // another time and logs what is wrong with it then.
    let modified = modified(&path);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            log_hidden(&path, modified, &format!("cannot read it: {err}"));
            return None;
        }
    };
    match parse_page(slug, &text) {
        Ok(page) => {
            KNOWN_PROBLEMS.solved(&path);
            let PageBody::Cards(cards) = &page.body;
            (!cards.sections.is_empty()).then_some(page)
        }
        Err(err) => {
            log_hidden(&path, modified, &format!("cannot parse it: {err}"));
            None
        }
    }
}

/// [`load_pages_from`] the site's content directory.
#[cfg(feature = "ssr")]
pub fn load_pages() -> Vec<TextPageLink> {
    load_pages_from(std::path::Path::new(&crate::gallery::content_dir()))
}

/// [`load_page_from`] the site's content directory.
#[cfg(feature = "ssr")]
pub fn load_page(slug: &str) -> Option<TextPage> {
    load_page_from(std::path::Path::new(&crate::gallery::content_dir()), slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(url: Option<&str>) -> Card {
        Card {
            id: String::new(),
            name: "Name".to_string(),
            url: url.map(str::to_string),
            website: None,
            summary: "Summary".to_string(),
            tags: Vec::new(),
            highlights: Vec::new(),
            image: None,
            image_alt: None,
            image_invert: false,
            image_card: None,
        }
    }

    fn with_image(image: Option<&str>, image_alt: Option<&str>) -> Card {
        Card {
            image: image.map(str::to_string),
            image_alt: image_alt.map(str::to_string),
            ..card(None)
        }
    }

    #[cfg(feature = "ssr")]
    fn named(names: &[&str]) -> Vec<Card> {
        names
            .iter()
            .map(|name| Card {
                name: (*name).to_string(),
                ..card(None)
            })
            .collect()
    }

    #[cfg(feature = "ssr")]
    fn section(heading: &str, cards: Vec<Card>) -> Section {
        Section {
            id: String::new(),
            heading: heading.to_string(),
            cards,
        }
    }

    /// A page with a Projects and a Contributions section holding these cards.
    #[cfg(feature = "ssr")]
    fn page_of(projects: Vec<Card>, contributions: Vec<Card>) -> CardsPage {
        CardsPage {
            intro: None,
            sections: vec![
                section("Projects", projects),
                section("Contributions", contributions),
            ],
        }
    }

    /// The ids of the cards named `projects` and `contributions` on such a page.
    #[cfg(feature = "ssr")]
    fn ids_of(projects: &[&str], contributions: &[&str]) -> (Vec<String>, Vec<String>) {
        card_ids(page_of(named(projects), named(contributions)), &[])
    }

    /// Each section's id and its cards' ids, once `page` has them.
    #[cfg(feature = "ssr")]
    fn heading_ids(page: CardsPage, elsewhere: &[&str]) -> Vec<(String, Vec<String>)> {
        page.with_heading_ids(elsewhere)
            .sections
            .into_iter()
            .map(|s| (s.id, s.cards.into_iter().map(|c| c.id).collect()))
            .collect()
    }

    /// The card ids of a [`page_of`] page.
    #[cfg(feature = "ssr")]
    fn card_ids(page: CardsPage, elsewhere: &[&str]) -> (Vec<String>, Vec<String>) {
        let mut ids = heading_ids(page, elsewhere)
            .into_iter()
            .map(|(_, cards)| cards);
        (ids.next().unwrap(), ids.next().unwrap())
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn section_ids_come_before_card_ids() {
        let page = page_of(named(&["Projects"]), named(&["Mesa"]));
        assert_eq!(
            heading_ids(page, &[]),
            [
                ("projects".to_string(), vec!["projects-2".to_string()]),
                ("contributions".to_string(), vec!["mesa".to_string()]),
            ]
        );
        // A card named like a section further down doesn't take that section's id.
        let ids = heading_ids(page_of(named(&["Contributions"]), named(&["Mesa"])), &[]);
        assert_eq!(ids[0].1, ["contributions-2"]);
        assert_eq!(ids[1].0, "contributions");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn section_ids_follow_the_same_rules_as_card_ids() {
        let page = CardsPage {
            intro: None,
            sections: ["Talks & Slides", "talks slides", "Leptos", "講演"]
                .map(|heading| section(heading, named(&["Card"])))
                .to_vec(),
        };
        let ids = heading_ids(page, &["leptos"]);
        let sections: Vec<&str> = ids.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(
            sections,
            ["talks-slides", "talks-slides-2", "leptos-2", "card"]
        );
        assert_eq!(ids[0].1, ["card-2"]);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn card_ids_are_names_in_lower_case_with_dashes() {
        let (projects, _) = ids_of(
            &[
                "Mesa",
                "Linux kernel: amdgpu",
                "  Qt: Quick Controls  ",
                "FinalBurn Neo",
                "C++",
                "tmux-powerkit",
                "melonDS 2",
            ],
            &[],
        );
        assert_eq!(
            projects,
            [
                "mesa",
                "linux-kernel-amdgpu",
                "qt-quick-controls",
                "finalburn-neo",
                "c",
                "tmux-powerkit",
                "melonds-2",
            ]
        );
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn card_ids_are_unique_on_the_page() {
        // The section headings keep their ids whatever the cards are called, and a
        // name that is taken gets the first free number.
        let (projects, contributions) = ids_of(
            &["Mesa", "Projects"],
            &["mesa", "Contributions", "Mesa 2", "Mesa"],
        );
        assert_eq!(projects, ["mesa", "projects-2"]);
        assert_eq!(
            contributions,
            ["mesa-2", "contributions-2", "mesa-2-2", "mesa-3"]
        );
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_card_named_like_an_id_elsewhere_on_the_page_gets_a_number() {
        let page = page_of(named(&["Leptos", "Footer"]), named(&["Leptos"]));
        let (projects, contributions) = card_ids(page, &["leptos", "footer"]);
        assert_eq!(projects, ["leptos-2", "footer-2"]);
        assert_eq!(contributions, ["leptos-3"]);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_name_without_ascii_letters_or_digits_gets_a_stand_in_id() {
        let (projects, _) = ids_of(&["日本", "!!!", "Café"], &[]);
        assert_eq!(projects, ["card", "card-2", "caf"]);
    }

    #[test]
    fn image_and_card_src_fall_back_to_each_other() {
        let pictured = |image: Option<&str>, card: Option<&str>| Card {
            image_card: card.map(str::to_string),
            ..with_image(image, None)
        };
        // (what full screen opens, what the card shows)
        let srcs = |e: &Card| {
            e.image()
                .map(|(src, _)| (src.to_string(), e.card_src(src).to_string()))
        };
        let pair = |full: &str, card: &str| Some((full.to_string(), card.to_string()));

        assert_eq!(
            srcs(&pictured(Some("/i.webp"), None)),
            pair("/i.webp", "/i.webp")
        );
        assert_eq!(
            srcs(&pictured(Some("/i.webp"), Some("  "))),
            pair("/i.webp", "/i.webp")
        );
        assert_eq!(
            srcs(&pictured(Some("/i.webp"), Some(" /card.webp "))),
            pair("/i.webp", "/card.webp")
        );
        // A card file set alone is the image, not dropped without a trace.
        assert_eq!(
            srcs(&pictured(None, Some("/card.webp"))),
            pair("/card.webp", "/card.webp")
        );
        assert_eq!(
            srcs(&pictured(Some(" "), Some("/card.webp"))),
            pair("/card.webp", "/card.webp")
        );
        assert_eq!(srcs(&pictured(None, Some(" "))), None);
    }

    #[test]
    fn image_is_none_when_unset_or_blank() {
        assert_eq!(with_image(None, None).image(), None);
        assert_eq!(with_image(Some(""), None).image(), None);
        assert_eq!(with_image(Some("   "), None).image(), None);
        // An alt without an image has nothing to describe.
        assert_eq!(with_image(None, Some("Alt")).image(), None);
    }

    #[test]
    fn image_trims_and_defaults_its_alt() {
        assert_eq!(
            with_image(Some(" /readme/x/card.webp "), None).image(),
            Some(("/readme/x/card.webp", "Name screenshot".to_string()))
        );
        assert_eq!(
            with_image(Some(" /readme/x/card.webp "), Some("  ")).image(),
            Some(("/readme/x/card.webp", "Name screenshot".to_string()))
        );
        assert_eq!(
            with_image(Some(" /readme/x/card.webp "), Some(" The home page ")).image(),
            Some(("/readme/x/card.webp", "The home page".to_string()))
        );
    }

    #[test]
    fn website_shows_as_its_bare_domain() {
        let site = |w: Option<&str>| Card {
            website: w.map(str::to_string),
            ..card(None)
        };

        assert_eq!(
            site(Some("https://redextape.com")).website(),
            Some(("https://redextape.com", "redextape.com"))
        );
        assert_eq!(
            site(Some("https://www.redextape.com/")).website(),
            Some(("https://www.redextape.com/", "redextape.com"))
        );
        assert_eq!(
            site(Some("http://example.com/app/")).website(),
            Some(("http://example.com/app/", "example.com/app"))
        );
        assert_eq!(
            site(Some(" https://a.example ")).website(),
            Some(("https://a.example", "a.example"))
        );
        // Blank must not render an empty link, same rule as `url`.
        assert_eq!(site(Some("   ")).website(), None);
        assert_eq!(site(None).website(), None);
    }

    #[test]
    fn blank_urls_are_not_links() {
        // A blank url must render the name as text, never as href="" — which
        // would be a link that silently reloads the current page.
        assert_eq!(card(None).link(), None);
        assert_eq!(card(Some("")).link(), None);
        assert_eq!(card(Some("   ")).link(), None);
        assert_eq!(
            card(Some(" https://a.example ")).link(),
            Some("https://a.example")
        );

        let blank = Highlight {
            title: "#1".to_string(),
            url: String::new(),
        };
        assert_eq!(blank.link(), None);
        let padded = Highlight {
            title: "#1".to_string(),
            url: " https://a.example/pull/1 ".to_string(),
        };
        assert_eq!(padded.link(), Some("https://a.example/pull/1"));
    }

    #[test]
    fn intro_text_ignores_blank() {
        let blank = CardsPage {
            intro: Some("   ".to_string()),
            ..CardsPage::default()
        };
        assert_eq!(blank.intro_text(), None);

        let set = CardsPage {
            intro: Some(" Hi ".to_string()),
            ..CardsPage::default()
        };
        assert_eq!(set.intro_text(), Some("Hi"));
    }

    /// The cards page `text` parses to, as `x.toml`.
    #[cfg(feature = "ssr")]
    fn parse_cards(text: &str) -> CardsPage {
        let PageBody::Cards(cards) = parse_page("x", text).unwrap().body;
        cards
    }

    /// A cards page with one card, whose table ends with `more`.
    #[cfg(feature = "ssr")]
    fn one_card(more: &str) -> String {
        format!(
            "type = \"cards\"\n[[sections]]\nheading = \"H\"\n\
             [[sections.cards]]\nname = \"x\"\nsummary = \"y\"\n{more}\n"
        )
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn sections_without_cards_are_left_out() {
        let page = parse_cards(&format!(
            "{}[[sections]]\nheading = \"Empty\"\n",
            one_card("")
        ));
        assert_eq!(
            page.sections,
            [section("H", page.sections[0].cards.clone())]
        );
        assert_eq!(page.sections[0].cards.len(), 1);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn parses_full_file() {
        let page = parse_page(
            "open-source",
            r##"
title = "Open Source"
type = "cards"
intro = "Things I build and fix."

[[sections]]
heading = "Projects"

[[sections.cards]]
name = "portfolio"
url = "https://example.com/portfolio"
website = "https://portfolio.example"
summary = "This site."
tags = ["Rust", "Leptos"]

[[sections]]
heading = "Contributions"

[[sections.cards]]
name = "Upstream"
url = "https://example.com/upstream"
summary = "Fixes."

[[sections.cards.highlights]]
title = "#7 A fix"
url = "https://example.com/upstream/pull/7"
"##,
        )
        .unwrap();

        assert_eq!(page.title, "Open Source");
        let PageBody::Cards(cards) = page.body;
        assert_eq!(cards.intro.as_deref(), Some("Things I build and fix."));
        let headings: Vec<&str> = cards.sections.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(headings, ["Projects", "Contributions"]);

        assert_eq!(cards.sections[0].cards.len(), 1);
        let project = &cards.sections[0].cards[0];
        assert_eq!(project.name, "portfolio");
        assert_eq!(
            project.url.as_deref(),
            Some("https://example.com/portfolio")
        );
        assert_eq!(
            project.website.as_deref(),
            Some("https://portfolio.example")
        );
        assert_eq!(project.summary, "This site.");
        assert_eq!(project.tags, vec!["Rust".to_string(), "Leptos".to_string()]);
        assert_eq!(project.highlights, Vec::<Highlight>::new());

        assert_eq!(cards.sections[1].cards.len(), 1);
        let contribution = &cards.sections[1].cards[0];
        assert_eq!(contribution.name, "Upstream");
        assert_eq!(
            contribution.highlights,
            vec![Highlight {
                title: "#7 A fix".to_string(),
                url: "https://example.com/upstream/pull/7".to_string(),
            }]
        );
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn optional_fields_default() {
        let page = parse_cards(&one_card(""));

        assert_eq!(page.intro, None);
        let card = &page.sections[0].cards[0];
        assert_eq!(card.url, None);
        assert_eq!(card.website, None);
        assert_eq!(card.tags, Vec::<String>::new());
        assert_eq!(card.highlights, Vec::<Highlight>::new());
        assert_eq!(card.image, None);
        assert_eq!(card.image_alt, None);
        assert!(!card.image_invert);
        assert_eq!(card.image_card, None);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn parses_image_fields() {
        let page = parse_cards(
            r#"
type = "cards"

[[sections]]
heading = "Projects"

[[sections.cards]]
name = "redextape"
summary = "A site."
image = "/readme/redextape/card.webp"
image_alt = "The redextape home page"
image_invert = true
image_card = "/readme/redextape/card-small.webp"

[[sections.cards]]
name = "Upstream"
summary = "Fixes."
image = "/readme/upstream/card.webp"
"#,
        );

        let [project, upstream] = &page.sections[0].cards[..] else {
            panic!("not two cards: {page:?}");
        };
        assert_eq!(
            project.image.as_deref(),
            Some("/readme/redextape/card.webp")
        );
        assert_eq!(
            project.image_alt.as_deref(),
            Some("The redextape home page")
        );
        assert_eq!(
            project.image(),
            Some((
                "/readme/redextape/card.webp",
                "The redextape home page".to_string()
            ))
        );

        assert!(project.image_invert);
        // The chain the card uses: image() for full screen, then card_src for the card.
        let (full, _) = project.image().unwrap();
        assert_eq!(project.card_src(full), "/readme/redextape/card-small.webp");

        assert_eq!(
            upstream.image(),
            Some((
                "/readme/upstream/card.webp",
                "Upstream screenshot".to_string()
            ))
        );
        assert!(!upstream.image_invert);
        let (full, _) = upstream.image().unwrap();
        assert_eq!(upstream.card_src(full), "/readme/upstream/card.webp");
    }

    /// The error `text` gives as `x.toml`.
    #[cfg(feature = "ssr")]
    fn parse_error(text: &str) -> String {
        parse_page("x", text).unwrap_err().to_string()
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn image_invert_must_be_a_bool() {
        let error = parse_error(&one_card("image_invert = \"true\""));
        assert!(error.contains("expected a boolean"), "{error}");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn unknown_image_key_is_rejected() {
        let error = parse_error(&one_card("image_url = \"/a.webp\""));
        assert!(error.contains("unknown field `image_url`"), "{error}");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn missing_required_field_is_rejected() {
        for (text, field) in [
            ("intro = \"hi\"\n", "type"),
            ("type = \"cards\"\n[[sections]]\n", "heading"),
            (
                "type = \"cards\"\n[[sections]]\nheading = \"H\"\n\
                 [[sections.cards]]\nname = \"x\"\n",
                "summary",
            ),
        ] {
            let error = parse_error(text);
            assert!(
                error.contains(&format!("missing field `{field}`")),
                "{error}"
            );
        }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn unknown_type_is_rejected() {
        let error = parse_error(&one_card("").replace("cards\"", "card\""));
        assert!(error.contains("unknown variant `card`"), "{error}");
        assert!(error.contains("line 1"), "{error}");
    }

    /// A typo, such as `highlight` for `highlights`, must surface as an error rather
    /// than silently drop the data the deployer meant to publish, and say on which line.
    #[cfg(feature = "ssr")]
    #[test]
    fn unknown_field_is_rejected() {
        for (text, field, line) in [
            (format!("heading = \"H\"\n{}", one_card("")), "heading", 1),
            (
                one_card("").replace("heading = \"H\"", "heading = \"H\"\nintro = \"I\""),
                "intro",
                4,
            ),
            (one_card("highlight = []"), "highlight", 7),
        ] {
            let error = parse_error(&text);
            assert!(
                error.contains(&format!("unknown field `{field}`")),
                "{error}"
            );
            assert!(error.contains(&format!("line {line}")), "{error}");
        }
    }

    // The server makes the ids, so one in a file would be overwritten without a word.
    #[cfg(feature = "ssr")]
    #[test]
    fn a_section_id_in_the_file_is_rejected() {
        let error = parse_error(&one_card("").replace("heading =", "id = \"x\"\nheading ="));
        assert!(error.contains("unknown field `id`"), "{error}");
        assert!(error.contains("line 3"), "{error}");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_card_id_in_the_file_is_rejected() {
        let error = parse_error(&one_card("id = \"x\""));
        assert!(error.contains("unknown field `id`"), "{error}");
        assert!(error.contains("line 7"), "{error}");
    }

    /// 2024-11-15 06:33:20 UTC, a modification time to give a file.
    #[cfg(feature = "ssr")]
    const MTIME: u64 = 1_731_652_400;

    /// A file at `dir/rel`, its folders made on the way, last modified at [`MTIME`].
    #[cfg(feature = "ssr")]
    fn file_at(dir: &std::path::Path, rel: &str) {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"webp").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(MTIME))
            .unwrap();
    }

    #[cfg(feature = "ssr")]
    fn with_images(image: Option<&str>, image_card: Option<&str>) -> Card {
        Card {
            image_card: image_card.map(str::to_string),
            ..with_image(image, None)
        }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn readme_images_carry_their_files_version() {
        let readme = tempfile::tempdir().unwrap();
        file_at(readme.path(), "x/full.webp");
        file_at(readme.path(), "x/card.webp");
        file_at(readme.path(), "my project/shot.webp");
        let page = page_of(
            vec![with_images(
                Some("/readme/x/full.webp"),
                Some(" /readme/x/card.webp "),
            )],
            vec![with_images(Some("/readme/my%20project/shot.webp"), None)],
        )
        .with_readme_versions(readme.path());

        let images = |c: &Card| (c.image.clone(), c.image_card.clone());
        assert_eq!(
            images(&page.sections[0].cards[0]),
            (
                Some("/readme/x/full.webp?v=1731652400".to_string()),
                Some("/readme/x/card.webp?v=1731652400".to_string())
            )
        );
        // The file is found by the decoded address, as the file server finds it.
        assert_eq!(
            images(&page.sections[1].cards[0]),
            (
                Some("/readme/my%20project/shot.webp?v=1731652400".to_string()),
                None
            )
        );
    }

    /// Only a file the `/readme` mount would serve gets a version. Any other address
    /// stays as written.
    #[cfg(feature = "ssr")]
    #[test]
    fn other_images_keep_their_address() {
        let root = tempfile::tempdir().unwrap();
        let readme = root.path().join("readme");
        file_at(&readme, "x/shot.webp");
        // There, but not a type the mount serves.
        file_at(&readme, "x/notes.toml");
        // Two folders up from x/: outside the mount, which refuses `..`.
        file_at(root.path(), "outside.webp");
        let kept = [
            "https://example.com/readme/x/shot.webp",
            "/content/x/shot.webp",
            "readme/x/shot.webp",
            "/readme/x/gone.webp",
            "/readme/x/notes.toml",
            "/readme/x",
            "/readme/x/shot.webp?w=1",
            "/readme/x/shot.webp#top",
            "/readme/x/../../outside.webp",
            "/readme/x/..%2F..%2Foutside.webp",
            "  ",
        ];
        let cards = kept
            .iter()
            .map(|&address| with_images(Some(address), Some(address)))
            .collect();
        let page = page_of(cards, Vec::new()).with_readme_versions(&readme);

        for (card, address) in page.sections[0].cards.iter().zip(kept) {
            assert_eq!(card.image.as_deref(), Some(address));
            assert_eq!(card.image_card.as_deref(), Some(address));
        }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn summaries_become_html() {
        let with_summary = |summary: &str| Card {
            summary: summary.to_string(),
            ..card(None)
        };
        let page = page_of(
            vec![with_summary("A [b](https://e.example)")],
            vec![with_summary("- x")],
        )
        .with_summaries_as_html();

        let summary = |n: usize| page.sections[n].cards[0].summary.as_str();
        assert!(
            summary(0)
                .contains(r#"<a href="https://e.example" target="_blank" rel="noopener">b</a>"#),
            "{}",
            summary(0)
        );
        assert!(summary(1).contains("<li>x</li>"), "{}", summary(1));
    }

    /// A content directory with these files in its `pages` folder.
    #[cfg(feature = "ssr")]
    fn dir_with(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("pages")).unwrap();
        for (name, text) in files {
            std::fs::write(dir.path().join("pages").join(name), text).unwrap();
        }
        dir
    }

    #[cfg(feature = "ssr")]
    fn slugs(dir: &tempfile::TempDir) -> Vec<String> {
        let pages = load_pages_from(dir.path());
        pages.into_iter().map(|page| page.slug).collect()
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn lists_pages_by_slug_with_titles() {
        let dir = dir_with(&[
            ("talks.toml", &one_card("")),
            (
                "open-source.toml",
                &format!("title = \"Things I Made\"\n{}", one_card("")),
            ),
        ]);
        let link = |slug: &str, title: &str| TextPageLink {
            slug: slug.to_string(),
            title: title.to_string(),
        };
        assert_eq!(
            load_pages_from(dir.path()),
            [link("open-source", "Things I Made"), link("talks", "talks")]
        );
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn title_defaults_to_the_file_name() {
        let blank = format!("title = \"  \"\n{}", one_card(""));
        let dir = dir_with(&[("a-talk-2.toml", &one_card("")), ("side-work.toml", &blank)]);
        let title = |slug: &str| load_page_from(dir.path(), slug).unwrap().title;
        assert_eq!(title("a-talk-2"), "a talk 2");
        assert_eq!(title("side-work"), "side work");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_broken_page_hides_only_itself() {
        let dir = dir_with(&[
            ("broken.toml", "not = [toml"),
            ("talks.toml", &one_card("")),
            ("typo.toml", &one_card("highlight = []")),
        ]);
        assert_eq!(slugs(&dir), ["talks"]);
        assert_eq!(load_page_from(dir.path(), "broken"), None);
        assert_eq!(load_page_from(dir.path(), "typo"), None);
        assert!(load_page_from(dir.path(), "talks").is_some());
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn reserved_and_non_slug_names_are_not_pages() {
        let good = one_card("");
        let reserved = RESERVED.map(|name| format!("{name}.toml"));
        let mut files: Vec<(&str, &str)> = reserved.iter().map(|n| (n.as_str(), &*good)).collect();
        for name in [
            "Open Source.toml",
            "Talks.toml",
            "café.toml",
            ".hidden.toml",
            ".toml",
            "a.b.toml",
            "-.toml",
            "-talks.toml",
            "talks-.toml",
            "x.toml.example",
            "notes.txt",
            "ok.toml",
        ] {
            files.push((name, &good));
        }
        let dir = dir_with(&files);
        assert_eq!(slugs(&dir), ["ok"]);
        for name in RESERVED {
            assert_eq!(load_page_from(dir.path(), name), None, "{name}");
        }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_problem_is_news_until_it_has_been_logged() {
        use std::time::{Duration, SystemTime};

        let known = KnownProblems::default();
        let (a, b) = (
            std::path::Path::new("a.toml"),
            std::path::Path::new("b.toml"),
        );
        let then = Some(SystemTime::UNIX_EPOCH);
        let later = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1));

        assert!(known.is_news(a, then, "typo"));
        assert!(!known.is_news(a, then, "typo"));
        // Another file's problem is its own.
        assert!(known.is_news(b, then, "typo"));
        assert!(!known.is_news(a, then, "typo"));
        // The file changed, though not for the better.
        assert!(known.is_news(a, later, "typo"));
        assert!(!known.is_news(a, later, "typo"));
        // Something else is wrong, with no change to the file.
        assert!(known.is_news(a, later, "cannot read"));
        assert!(!known.is_news(a, later, "cannot read"));
        // Fixed, then broken the same way again.
        known.solved(a);
        assert!(known.is_news(a, later, "cannot read"));
        assert!(!known.is_news(b, then, "typo"));
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn requests_at_the_same_time_log_a_problem_once() {
        let known = KnownProblems::default();
        let start = std::sync::Barrier::new(8);
        let logged = std::thread::scope(|scope| {
            let requests: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        known.is_news(std::path::Path::new("a.toml"), None, "typo")
                    })
                })
                .collect();
            requests
                .into_iter()
                .map(|request| request.join().unwrap())
                .filter(|news| *news)
                .count()
        });
        assert_eq!(logged, 1);
    }

    /// The files in `dir`'s pages folder with a problem the server has logged.
    #[cfg(feature = "ssr")]
    fn logged_in(dir: &tempfile::TempDir) -> Vec<String> {
        let pages = dir.path().join("pages");
        let known = KNOWN_PROBLEMS.lock();
        let mut names: Vec<String> = known
            .keys()
            .filter_map(|path| path.strip_prefix(&pages).ok())
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn problems_are_kept_only_while_they_last() {
        let good = one_card("");
        let dir = dir_with(&[
            ("Bad Name.toml", &good),
            ("about.toml", &good),
            ("broken.toml", "not = [toml"),
            ("talks.toml", &good),
        ]);
        let pages = dir.path().join("pages");

        // The second time as well, with every problem already logged.
        for _ in 0..2 {
            load_pages_from(dir.path());
            assert_eq!(
                logged_in(&dir),
                ["Bad Name.toml", "about.toml", "broken.toml"]
            );
        }

        std::fs::write(pages.join("broken.toml"), &good).unwrap();
        std::fs::remove_file(pages.join("about.toml")).unwrap();
        load_pages_from(dir.path());
        assert_eq!(logged_in(&dir), ["Bad Name.toml"]);

        std::fs::remove_dir_all(&pages).unwrap();
        load_pages_from(dir.path());
        assert_eq!(logged_in(&dir), Vec::<String>::new());
    }

    // Building the routes takes a tokio runtime, and #[serial], for the reasons given at
    // `PAGES` in trailing_slash's tests.
    #[cfg(feature = "ssr")]
    #[test]
    #[serial_test::serial]
    fn every_fixed_one_segment_route_is_reserved() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let _entered = runtime.enter();
        let routes = leptos_axum::generate_route_list(crate::app::App);
        let fixed: Vec<&str> = routes
            .iter()
            .filter_map(|route| route.path().strip_prefix('/'))
            .filter(|path| !path.is_empty() && !path.contains(['/', '{']))
            .collect();
        assert!(fixed.contains(&"about"), "{fixed:?}");
        for name in fixed {
            assert!(RESERVED.contains(&name), "{name}");
        }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn load_page_refuses_a_slug_that_is_a_path() {
        let good = one_card("");
        let dir = dir_with(&[("A.toml", &good), (".toml", &good)]);
        // Each names a file that is there, so only the slug check turns it down.
        std::fs::write(dir.path().join("x.toml"), &good).unwrap();
        std::fs::create_dir(dir.path().join("pages/a")).unwrap();
        std::fs::write(dir.path().join("pages/a/b.toml"), &good).unwrap();
        for slug in ["../x", "a/b", "A", ""] {
            let path = dir.path().join("pages").join(format!("{slug}.toml"));
            assert!(path.exists(), "{slug:?}");
            assert_eq!(load_page_from(dir.path(), slug), None, "{slug:?}");
        }
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn missing_file_or_folder_loads_as_none() {
        let dir = dir_with(&[]);
        assert_eq!(load_page_from(dir.path(), "x"), None);
        let bare = tempfile::tempdir().unwrap();
        assert_eq!(load_page_from(bare.path(), "x"), None);
        assert_eq!(load_pages_from(bare.path()), []);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn a_page_without_cards_is_hidden() {
        // An intro or a heading alone would render a page with nothing under it.
        let dir = dir_with(&[
            ("intro.toml", "type = \"cards\"\nintro = \"hi\"\n"),
            (
                "heading.toml",
                "type = \"cards\"\n[[sections]]\nheading = \"H\"\n",
            ),
        ]);
        assert_eq!(slugs(&dir), Vec::<String>::new());
        assert_eq!(load_page_from(dir.path(), "intro"), None);
        assert_eq!(load_page_from(dir.path(), "heading"), None);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn valid_file_loads_as_some() {
        let dir = dir_with(&[("x.toml", &one_card(""))]);
        let page = load_page_from(dir.path(), "x").unwrap();
        let PageBody::Cards(cards) = page.body;
        assert_eq!(cards.sections[0].cards[0].name, "x");
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn example_file_parses_and_has_cards() {
        // The example is the format's documentation; a schema change that breaks it
        // must fail here rather than in a deployer's hands.
        let example = include_str!("../public/content/pages/open-source.toml.example");
        let page = parse_page("open-source", example).unwrap();
        assert_eq!(page.title, "Open Source");
        let PageBody::Cards(cards) = page.body;
        let headings: Vec<&str> = cards.sections.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(headings, ["Projects", "Contributions"]);
    }
}
