//! Font files by the names inside them: HarmonyOS has no fontconfig. ArkUI gets loaded faces from JavaScript.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

const SYSTEM_FONTS: &str = "/system/fonts";
const LEGACY_FAMILY: u16 = 1;
const TYPOGRAPHIC_FAMILY: u16 = 16;
const MAC_PLATFORM: u16 = 1;
const ENGLISH: u16 = 0x409;

/// Bumped whenever fonts or family mappings change.
static GENERATION: AtomicU64 = AtomicU64::new(1);

pub fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}

struct Mapping {
    actual: String,
    weight: (i32, i32),
    italic: bool,
}

#[derive(Default)]
struct Registry {
    /// Families inside each registered file.
    files: HashMap<PathBuf, Vec<String>>,
    /// Loaded faces per lowercased CSS family.
    mappings: HashMap<String, Vec<Mapping>>,
}

fn registry() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(Default::default)
}

fn read(file: &File, at: u64, length: usize) -> Option<Vec<u8>> {
    let mut bytes = vec![0; length];
    file.read_exact_at(&mut bytes, at).ok()?;
    Some(bytes)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The families of a TrueType or OpenType file (the first font of a collection), best name first.
fn families_in(path: &Path) -> Option<Vec<String>> {
    let file = File::open(path).ok()?;
    let mut start = 0;
    let mut header = read(&file, 0, 12)?;
    if &header[..4] == b"ttcf" {
        start = u32_at(&read(&file, 12, 4)?, 0)? as u64;
        header = read(&file, start, 12)?;
    }
    if !matches!(&header[..4], [0, 1, 0, 0] | b"OTTO" | b"true") {
        return None;
    }
    let tables = read(&file, start + 12, u16_at(&header, 4)? as usize * 16)?;
    let entry = tables.chunks_exact(16).find(|entry| &entry[..4] == b"name")?;
    let names = read(&file, u32_at(entry, 8)? as u64, u32_at(entry, 12)? as usize)?;
    let strings = u16_at(&names, 4)? as usize;
    let mut found = Vec::new();
    for i in 0..u16_at(&names, 2)? as usize {
        let field = |n: usize| u16_at(&names, 6 + i * 12 + n * 2);
        let (platform, language, id) = (field(0)?, field(2)?, field(3)?);
        if id != LEGACY_FAMILY && id != TYPOGRAPHIC_FAMILY {
            continue;
        }
        let at = strings + field(5)? as usize;
        let Some(bytes) = names.get(at..at + field(4)? as usize) else {
            continue;
        };
        let name = if platform == MAC_PLATFORM {
            bytes.iter().map(|byte| *byte as char).collect()
        } else {
            String::from_utf16_lossy(&bytes.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>())
        };
        found.push(((id != TYPOGRAPHIC_FAMILY, language != ENGLISH), name));
    }
    found.sort_by_key(|(rank, _)| *rank);
    let mut families: Vec<String> = Vec::new();
    for (_, name) in found {
        if !families.contains(&name) {
            families.push(name);
        }
    }
    Some(families)
}

/// Lowercased families of the system's fonts.
fn system_families() -> &'static HashSet<String> {
    static FAMILIES: OnceLock<HashSet<String>> = OnceLock::new();
    FAMILIES.get_or_init(|| {
        std::fs::read_dir(SYSTEM_FONTS)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| families_in(&entry.path()))
            .flatten()
            .map(|family| family.to_lowercase())
            .collect()
    })
}

pub fn app_font_count() -> i32 {
    registry().lock().unwrap().files.len() as i32
}

/// Whether there is a family by exactly this name (no substitution).
pub fn family_exists(family: &str) -> bool {
    let key = family.trim().to_lowercase();
    let loaded = registry().lock().unwrap().files.values().flatten().any(|known| known.to_lowercase() == key);
    loaded || system_families().contains(&key)
}

/// The family of the best loaded face registered for a CSS family.
pub fn mapped_family(css_family: &str, weight: i32, italic: bool) -> Option<String> {
    let r = registry().lock().unwrap();
    let list = r.mappings.get(&css_family.to_lowercase())?;
    list.iter()
        .min_by_key(|m| {
            let (lo, hi) = m.weight;
            (lo - weight).max(weight - hi).max(0) + if m.italic == italic { 0 } else { 1000 }
        })
        .map(|m| m.actual.clone())
}

/// Registers a font file for a CSS family; returns the family inside the file.
pub fn register(path: &Path, css_family: &str, weight: (i32, i32), italic: bool) -> Result<String, String> {
    let mut r = registry().lock().unwrap();
    let mut changed = false;
    if !r.files.contains_key(path) {
        let families = families_in(path).ok_or_else(|| {
            let problem = if path.exists() { "Unsupported font file" } else { "Font file not found:" };
            format!("{problem} {}", path.display())
        })?;
        r.files.insert(path.to_path_buf(), families);
        changed = true;
    }
    let actual = r.files[path].first().cloned().unwrap_or_else(|| css_family.to_string());
    let list = r.mappings.entry(css_family.to_lowercase()).or_default();
    if !list.iter().any(|m| m.actual == actual && m.weight == weight && m.italic == italic) {
        list.push(Mapping { actual: actual.clone(), weight, italic });
        changed = true;
    }
    if changed {
        GENERATION.fetch_add(1, Ordering::AcqRel);
    }
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../ios/FontManager/Tests/FontManagerTests/Fixtures").join(name)
    }

    #[test]
    fn registers_and_maps() {
        let path = fixture("stix_two_text_bold.ttf");
        let actual = register(&path, "Alias", (700, 700), false).unwrap();
        assert!(actual.starts_with("STIX Two Text"), "{actual}");
        assert!(family_exists(&actual.to_uppercase()));
        assert!(!family_exists("NoSuchFamily12345"));
        assert_eq!(mapped_family("ALIAS", 400, true).as_deref(), Some(actual.as_str()));
        let before = generation();
        register(&path, "alias", (700, 700), false).unwrap();
        assert_eq!(generation(), before, "re-registering changes nothing");
    }

    #[test]
    fn refuses_what_is_not_a_font() {
        assert!(register(Path::new("/nonexistent.ttf"), "x", (400, 400), false).unwrap_err().contains("not found"));
        assert!(register(Path::new(file!()), "x", (400, 400), false).is_err());
        assert!(register(&Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"), "x", (400, 400), false).unwrap_err().contains("Unsupported"));
    }
}
