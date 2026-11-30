//! The choices of an entry that names a source (`enum-from = "resource:theme"`): [`ChoiceSource`] and [`CatalogFile::fill`].
//!
//! Pattern: Strategy – the source of the names is handed in ([`ChoiceSource`]); the reader has no case per source.

use fs_types::coded::Coded;

use crate::catalog_file::CatalogFile;
use crate::codes::{SettingCode, keys};
use crate::value::{Kind, Value};

/// Pattern: Strategy – die Namen einer Quelle zur Laufzeit.
///
/// The file only names the source (`resource:theme`, the text of `enum-from`); the program that knows the source hands
/// its names in. One adapter serves every entry of its sources, the reader has no case per source.
pub trait ChoiceSource {
    /// The names of the source `from` (the whole text of `enum-from`). `None`: the source is unknown (that is an error
    /// of the file, `catalog-invalid` with `cause` = `enum-from`). `Some` of an empty list: the source has no names, the
    /// entry keeps only its default (no error).
    fn choices(&self, from: &str) -> Option<Vec<String>>;
}

impl CatalogFile {
    /// Gives every entry with `enum-from` its list: the default first, then the names of `source` (the default not twice).
    /// The list stands from now on; a later change of the source is not read (the caller fills again from a new parse).
    ///
    /// # Errors
    /// `catalog-invalid` (`file`, `cause` = `enum-from`, `key`) when `source` does not know the source of an entry.
    pub fn fill(mut self, source: &dyn ChoiceSource) -> Result<Self, Coded<SettingCode>> {
        for (key, from) in std::mem::take(&mut self.open) {
            let names = source.choices(&from).ok_or_else(|| self.unfilled(&key))?;
            if let Some(d) = self.list.iter_mut().find(|d| d.key == key)
                && let Value::Choice(first) = &d.default
            {
                let mut all = vec![first.clone()];
                all.extend(names.into_iter().filter(|n| n != first));
                d.kind = Kind::Choice { keys: all };
            }
        }
        Ok(self)
    }

    /// `catalog-invalid` (`enum-from`) while an entry waits for its list: never silently "the default only".
    pub(crate) fn check_filled(&self) -> Result<(), Coded<SettingCode>> {
        self.open.keys().next().map_or(Ok(()), |k| Err(self.unfilled(k)))
    }

    fn unfilled(&self, key: &crate::names::SettingKey) -> Coded<SettingCode> {
        Coded::new(SettingCode::CatalogInvalid)
            .with_text(keys::FILE, self.file.as_str())
            .with_text(keys::CAUSE, "enum-from")
            .with_text(keys::KEY, key.as_str())
    }
}

