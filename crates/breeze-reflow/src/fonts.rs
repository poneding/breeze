//! System fonts for MuPDF, resolved by family and reused across requests.
//!
//! `mupdf`'s own system loader asks `font-kit` for a PostScript name first, and
//! `font-kit` answers that by walking every installed family and parsing every
//! face — about a second on a stock Windows font collection. MuPDF's HTML and
//! EPUB story layout resolves the default font once per styled block on every
//! stabilisation pass, so a chapter of a few dozen paragraphs used to spend
//! close to a minute inside that scan before any page was drawn.
//!
//! This loader resolves the CSS generic families through `font-kit`'s own
//! generic names, looks up real families directly, and only consults a
//! PostScript index (built once) when a name looks like one. Resolved face bytes
//! are cached, so a repeat request copies a cached face into MuPDF instead of
//! searching the system again. The crate compiles `mupdf` without its
//! `system-fonts` feature: this loader replaces that path rather than running
//! beside it.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use font_kit::family_name::FamilyName;
use font_kit::handle::Handle;
use font_kit::properties::{Properties, Style, Weight};
use font_kit::source::SystemSource;
use mupdf::{Font, FontHints, FontLoader};

/// Install the system font loader for this process.
///
/// MuPDF caches resolved fonts per context, so call this before opening
/// documents. Calling it again is a no-op.
pub fn install() {
    static INSTALLED: OnceLock<()> = OnceLock::new();
    INSTALLED.get_or_init(|| mupdf::set_font_loader(SystemFonts::default()));
}

/// A request shape: MuPDF asks for the same family, weight and style again and
/// again across blocks and stabilisation passes.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    name: String,
    bold: bool,
    italic: bool,
    exact: bool,
}

/// Font bytes ready to hand to MuPDF.
#[derive(Clone)]
struct Face {
    family: String,
    data: Arc<Vec<u8>>,
    index: i32,
}

#[derive(Default)]
struct SystemFonts {
    faces: RwLock<HashMap<Key, Option<Face>>>,
    /// PostScript name to face handle, built on first use.
    postscript: OnceLock<HashMap<String, Handle>>,
}

impl FontLoader for SystemFonts {
    fn load_font(&self, name: &str, hints: FontHints) -> Option<Font> {
        let key = Key {
            name: name.to_owned(),
            bold: hints.bold,
            italic: hints.italic,
            exact: hints.needs_exact_metrics,
        };
        let cached = self
            .faces
            .read()
            .ok()
            .and_then(|faces| faces.get(&key).cloned());
        let face = match cached {
            Some(face) => face,
            None => {
                let face = self.resolve(name, hints);
                if let Ok(mut faces) = self.faces.write() {
                    faces.insert(key, face.clone());
                }
                face
            }
        }?;
        materialize(&face, hints)
    }
}

fn materialize(face: &Face, hints: FontHints) -> Option<Font> {
    let font = Font::from_bytes_with_index(&face.family, face.index, &face.data).ok()?;
    if hints.needs_exact_metrics
        && ((hints.bold && !font.is_bold()) || (hints.italic && !font.is_italic()))
    {
        return None;
    }
    Some(font)
}

impl SystemFonts {
    fn resolve(&self, name: &str, hints: FontHints) -> Option<Face> {
        let source = SystemSource::new();
        let mut properties = Properties::new();
        properties
            .weight(if hints.bold {
                Weight::BOLD
            } else {
                Weight::NORMAL
            })
            .style(if hints.italic {
                Style::Italic
            } else {
                Style::Normal
            });
        if let Some(generic) = generic_family(name)
            && let Ok(handle) = source.select_best_match(&[generic], &properties)
            && let Some(face) = Face::from_handle(&handle)
        {
            return Some(face);
        }
        for candidate in family_candidates(name) {
            if let Ok(handle) =
                source.select_best_match(&[FamilyName::Title(candidate)], &properties)
                && let Some(face) = Face::from_handle(&handle)
            {
                return Some(face);
            }
        }
        // A PostScript name (from a PDF) can name a face whose family does not
        // match its typographic spelling. The index costs one full scan, so it
        // is built only for names that look like PostScript names.
        if let Some(candidate) = postscript_name(name) {
            let index = self
                .postscript
                .get_or_init(|| build_postscript_index(&source));
            if let Some(handle) = index.get(&candidate.to_lowercase())
                && let Some(face) = Face::from_handle(handle)
            {
                return Some(face);
            }
        }
        None
    }
}

/// The CSS generic family a name stands for, as `font-kit` knows them.
///
/// MuPDF hands HTML's default families (`serif` and friends) to the system
/// loader before its own built-in default is consulted, so these must map to
/// the platform's generic names rather than be treated as family titles.
fn generic_family(name: &str) -> Option<FamilyName> {
    let lower = name.to_ascii_lowercase();
    let generic = match lower.as_str() {
        "serif" => FamilyName::Serif,
        "sans-serif" | "sans serif" | "sans" => FamilyName::SansSerif,
        "monospace" | "mono" => FamilyName::Monospace,
        "cursive" => FamilyName::Cursive,
        "fantasy" => FamilyName::Fantasy,
        _ => return None,
    };
    Some(generic)
}

/// Names to try as a typographic family: the request itself, then the forms
/// with a PDF subset prefix or a font-package suffix removed.
fn family_candidates(name: &str) -> Vec<String> {
    let mut candidates = vec![name.to_owned()];
    let stripped = strip_subset(name);
    if stripped != name {
        candidates.push(stripped.to_owned());
    }
    for candidate in candidates.clone() {
        let trimmed = strip_suffixes(&candidate);
        if trimmed != candidate {
            candidates.push(trimmed.to_owned());
        }
    }
    candidates
}

/// PostScript name to try: the request without a PDF subset prefix, which is
/// the spelling font collections use.
///
/// PostScript names contain no whitespace and mixed case; a CSS family with a
/// space is not one, and building the index for it would be wasted work.
fn postscript_name(name: &str) -> Option<&str> {
    let bare = strip_subset(name);
    (!bare.contains(char::is_whitespace) && bare.chars().any(|c| c.is_ascii_uppercase()))
        .then_some(bare)
}

/// Remove a PDF subset prefix, six uppercase letters and a plus sign, from a
/// font name. `ABCDEF+Arial-Bold` names the face `Arial-Bold`.
fn strip_subset(name: &str) -> &str {
    let bytes = name.as_bytes();
    if bytes.len() > 7
        && bytes[6] == b'+'
        && bytes[..6].iter().all(u8::is_ascii_uppercase)
        && name.is_char_boundary(7)
    {
        &name[7..]
    } else {
        name
    }
}

/// Remove the suffixes MuPDF's own loader strips before matching a family:
/// `ArialMT` is Arial, `HelveticaPS` is Helvetica, and CID fonts carry
/// `IdentityH`.
fn strip_suffixes(name: &str) -> &str {
    let mut name = name;
    loop {
        let mut stripped = false;
        for suffix in ["MT", "PS", "IdentityH"] {
            if let Some(rest) = name.strip_suffix(suffix) {
                name = rest;
                stripped = true;
            }
        }
        if !stripped {
            return name;
        }
    }
}

fn build_postscript_index(source: &SystemSource) -> HashMap<String, Handle> {
    let mut index = HashMap::new();
    let Ok(families) = source.all_families() else {
        return index;
    };
    for family in families {
        let Ok(handles) = source.select_family_by_name(&family) else {
            continue;
        };
        for handle in handles.fonts() {
            let Ok(font) = handle.load() else {
                continue;
            };
            if let Some(name) = font.postscript_name() {
                index
                    .entry(name.to_lowercase())
                    .or_insert_with(|| handle.clone());
            }
        }
    }
    index
}

impl Face {
    fn from_handle(handle: &Handle) -> Option<Face> {
        let index = match handle {
            Handle::Path { font_index, .. } | Handle::Memory { font_index, .. } => *font_index,
        };
        let font = handle.load().ok()?;
        let data = font.copy_font_data()?;
        let index = i32::try_from(index).ok()?;
        Some(Face {
            family: font.family_name(),
            data,
            index,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_generic_families_map_to_the_platform_generics() {
        assert!(matches!(generic_family("serif"), Some(FamilyName::Serif)));
        assert!(matches!(
            generic_family("Sans-Serif"),
            Some(FamilyName::SansSerif)
        ));
        assert!(matches!(
            generic_family("monospace"),
            Some(FamilyName::Monospace)
        ));
        assert!(matches!(
            generic_family("cursive"),
            Some(FamilyName::Cursive)
        ));
        assert!(matches!(
            generic_family("fantasy"),
            Some(FamilyName::Fantasy)
        ));
        assert!(generic_family("Georgia").is_none());
        assert!(generic_family("Fira Sans").is_none());
    }

    #[test]
    fn pdf_subset_prefixes_are_removed_and_others_kept() {
        assert_eq!(strip_subset("ABCDEF+Arial-Bold"), "Arial-Bold");
        assert_eq!(strip_subset("Arial-Bold"), "Arial-Bold");
        // Six lowercase letters are not a subset prefix.
        assert_eq!(strip_subset("abcdef+Arial"), "abcdef+Arial");
        // Shorter names cannot carry a prefix and a face name.
        assert_eq!(strip_subset("AB+CD"), "AB+CD");
    }

    #[test]
    fn package_suffixes_are_removed_like_mupdf_does() {
        assert_eq!(strip_suffixes("ArialMT"), "Arial");
        assert_eq!(strip_suffixes("TimesNewRomanPSMT"), "TimesNewRoman");
        assert_eq!(strip_suffixes("Helvetica"), "Helvetica");
        assert_eq!(strip_suffixes("Some-IdentityH"), "Some-");
    }

    #[test]
    fn family_candidates_include_the_subset_and_suffix_stripped_forms() {
        let candidates = family_candidates("ABCDEF+ArialPS");
        assert_eq!(candidates[0], "ABCDEF+ArialPS");
        assert!(candidates.contains(&"ArialPS".to_owned()));
        assert!(candidates.contains(&"Arial".to_owned()));
    }

    #[test]
    fn postscript_names_are_only_bare_mixed_case_names() {
        assert_eq!(postscript_name("ABCDEF+Arial-Bold"), Some("Arial-Bold"));
        assert_eq!(postscript_name("Arial-Bold"), Some("Arial-Bold"));
        assert_eq!(postscript_name("Fira Sans"), None);
        assert_eq!(postscript_name("serif"), None);
    }
}
