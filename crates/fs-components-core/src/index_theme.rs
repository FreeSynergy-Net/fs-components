//! An `index.theme` file (freedesktop Icon Theme and Sound Theme Specification): the list of parents, the directories,
//! the groups and their keys.
//!
//! Pattern: Adapter – a thin face over `freedesktop_entry_parser` (the Desktop Entry syntax both specifications
//! prescribe, through its low-level API: no `indexmap` pin); there is no parser of our own here. Where a key is given twice (also over two
//! groups of the same name), the LAST value wins, as the hand-written reader before it did. Keys with the prefix `x-freesynergy-` are ordinary keys.

use freedesktop_entry_parser::low_level::parse_entry_str;

/// The file is not an `index.theme` (not valid Desktop Entry syntax); `detail` is the message of the parser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexError {
    /// The message of the parser.
    pub detail: String,
}

impl std::fmt::Display for IndexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "index.theme not readable: {}", self.detail)
    }
}

impl std::error::Error for IndexError {}

/// The head groups of the two specifications: icon themes and sound themes.
const HEADS: [&str; 2] = ["Icon Theme", "Sound Theme"];

/// A parsed `index.theme`.
#[derive(Debug)]
pub struct IndexTheme {
    groups: Vec<(String, Vec<(String, String)>)>,
}

/// One group (`[name]`) of an `index.theme`.
#[derive(Clone, Copy, Debug)]
pub struct Group<'a> {
    pairs: &'a [(String, String)],
}

impl IndexTheme {
    /// Reads the text.
    ///
    /// # Errors
    /// [`IndexError`] if the text is not valid Desktop Entry syntax; a broken file never panics.
    pub fn parse(text: &str) -> Result<Self, IndexError> {
        let mut groups: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for section in parse_entry_str(text.as_bytes()) {
            let section = section.map_err(|e| IndexError {
                detail: short(&e.to_string()),
            })?;
            // A group given twice is one group.
            let at = match groups.iter().position(|(t, _)| t == section.title) {
                Some(at) => at,
                None => {
                    groups.push((section.title.to_string(), Vec::new()));
                    groups.len() - 1
                }
            };
            groups[at].1.extend(
                section
                    .attrs
                    .into_iter()
                    .map(|a| (a.name.to_string(), a.value.into_owned())),
            );
        }
        Ok(Self { groups })
    }

    /// The group `name`, if the file has it.
    pub fn group(&self, name: &str) -> Option<Group<'_>> {
        self.groups
            .iter()
            .find(|(title, _)| title == name)
            .map(|(_, pairs)| Group { pairs })
    }

    /// The head group: `Icon Theme`, else `Sound Theme`.
    pub fn head(&self) -> Option<Group<'_>> {
        HEADS.iter().find_map(|name| self.group(name))
    }

    /// The value of `key` in the group `group` (the last one if it is given twice).
    pub fn value(&self, group: &str, key: &str) -> Option<&str> {
        self.group(group)?.value(key)
    }

    /// The parents (`Inherits`, comma separated, spaces around the names dropped, empty parts dropped).
    pub fn inherits(&self) -> Vec<&str> {
        self.head().map(|h| h.list("Inherits")).unwrap_or_default()
    }

    /// The directories (`Directories`, same notation as `Inherits`).
    pub fn directories(&self) -> Vec<&str> {
        self.head()
            .map(|h| h.list("Directories"))
            .unwrap_or_default()
    }
}

impl<'a> Group<'a> {
    /// The value of `key` (the last one if it is given twice), trimmed.
    pub fn value(&self, key: &str) -> Option<&'a str> {
        self.pairs
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.trim())
    }

    /// The value of `key` as a number, if it is one.
    pub fn number(&self, key: &str) -> Option<u32> {
        self.value(key)?.parse().ok()
    }

    /// The value of `key` as a comma separated list; missing key is the empty list.
    pub fn list(&self, key: &str) -> Vec<&'a str> {
        self.value(key)
            .map(|v| {
                v.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// The first line of a parser message, at most 80 characters (the parser appends the rest of the file).
fn short(message: &str) -> String {
    message
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect()
}
