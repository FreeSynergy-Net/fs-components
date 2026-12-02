//! The answer to the command `app.settings`: the gathered catalog as data ([`SettingsView`]).
//!
//! Pattern: Command Handler + Specification – `answer_for` filters the gathered catalog by the owner named in the request; `answer(key)` is `answer_for(None, key)` (the one handler of `fs_components_commands::standard::SETTINGS` (the literal is checked against it in `fs-components-app`); the host calls it, the shell never draws).
//! The scaffold only DELIVERS: no widget, nothing shown, nothing stored. The form `settings` (Forms) draws the view; a
//! change goes through `fs-settings`, never through this type.
//!
//! The parameter `key` (optional, a declared setting or a group id):
//! - none: every group;
//! - the key of a declared setting: only that group, with only that entry;
//! - the id of a group: only that group;
//! - anything else: an EMPTY list, no error (the jump of a remembered answer may name a setting that is gone).

use crate::catalog_file::owns_key;
use crate::{Catalog, CatalogFile, Coded, Declaration, Owner, SettingCode};
use std::collections::BTreeMap;

use crate::view::{EntryKind, EntryView, GroupView, SettingsView, per_device};

/// The id of the command this type answers.
pub const COMMAND: &str = "app.settings";

/// The handler of `app.settings`: holds the gathered [`Catalog`] (scaffold and every installed package).
#[derive(Clone, Debug, Default)]
pub struct SettingsAnswer {
    catalog: Catalog,
}

impl SettingsAnswer {
    /// An answer over `catalog` (an empty catalog answers with an empty list).
    #[must_use]
    pub fn new(catalog: Catalog) -> Self {
        Self { catalog }
    }

    /// The answer over the files of several packages, gathered as [`CatalogFile::gather`] does.
    ///
    /// # Errors
    /// `catalog-clash` and `default-invalid` of [`CatalogFile::gather`].
    pub fn from_files(files: &[&CatalogFile]) -> Result<Self, Coded<SettingCode>> {
        Ok(Self::new(CatalogFile::gather(files)?))
    }

    /// The data for `app.settings`, with the optional parameter `key` (see the module doc): every owner.
    #[must_use]
    pub fn answer(&self, key: Option<&str>) -> SettingsView {
        self.answer_for(None, key)
    }

    /// The data for `app.settings` of ONE owner (`Some`: only the keys that lie under its prefix, `program.<name>.`; an
    /// owner that declares nothing gives an EMPTY list, no error) or of all (`None`), then narrowed by `key` as in
    /// [`SettingsAnswer::answer`].
    #[must_use]
    pub fn answer_for(&self, owner: Option<&Owner>, key: Option<&str>) -> SettingsView {
        let own = |d: &&Declaration| owner.is_none_or(|o| owns_key(o, d.key.as_str()));
        let mut groups: BTreeMap<&str, Vec<&Declaration>> = BTreeMap::new();
        for d in self.catalog.iter().filter(own) {
            groups.entry(d.group.as_str()).or_default().push(d);
        }
        let exact = key.and_then(|k| {
            self.catalog
                .iter()
                .filter(own)
                .find(|d| d.key.as_str() == k)
        });
        let groups = groups
            .into_iter()
            .filter_map(|(id, list)| {
                let list: Vec<&Declaration> = match (key, exact) {
                    (None, _) => list,
                    (Some(_), Some(d)) if d.group.as_str() == id => vec![d],
                    (Some(k), None) if k == id => list,
                    _ => return None,
                };
                Some(GroupView {
                    id: id.to_owned(),
                    label_key: format!("setting-group-{id}"),
                    entries: list.into_iter().map(entry).collect(),
                })
            })
            .collect();
        SettingsView { groups }
    }
}

fn entry(d: &Declaration) -> EntryView {
    EntryView {
        key: d.key.as_str().to_owned(),
        kind: EntryKind::of(&d.kind, &|c| d.choice_key(c)),
        default: d.default.to_raw(),
        per_device: per_device(d.place),
        human_only: d.human_only,
        label_key: d.label_key(),
        about_key: d.about_key(),
    }
}
