//! E0-1 of S2a: the place of the package file per kind of owner, `owned_by`, and the empty list that is valid.
use fs_settings::{CatalogFile, CatalogPlace, Owner, OwnerKind};

fn owner(kind: OwnerKind, name: &str) -> Owner {
    Owner::new(kind, name).unwrap()
}

/// The mandatory but empty file: `setting = []` is accepted and declares nothing.
#[test]
fn an_empty_setting_list_is_accepted() {
    let f =
        CatalogFile::parse("version = \"0.1\"\nsetting = []\n", "catalog/settings.toml").unwrap();
    assert_eq!(f.owners().len(), 0);
    assert!(f.owned_by(&owner(OwnerKind::Program, "tasks")));
    assert!(CatalogFile::gather(&[&f]).is_ok());
}

/// The relative path is one for all kinds; the installed root differs by kind.
#[test]
fn one_file_name_a_root_per_kind() {
    assert_eq!(CatalogPlace::FILE, "catalog/settings.toml");
    let p = owner(OwnerKind::Program, "tasks");
    let m = owner(OwnerKind::Module, "planning");
    let s = owner(OwnerKind::Framework, "open");
    assert_eq!(
        CatalogPlace::of(OwnerKind::Program).installed(&p).unwrap(),
        "/usr/share/freesynergy/programs/tasks/catalog/settings.toml"
    );
    assert_eq!(
        CatalogPlace::of(OwnerKind::Module).installed(&m).unwrap(),
        "/usr/libexec/freesynergy/modules/planning/catalog/settings.toml"
    );
    // the scaffold is one place for all `fs.*` areas
    assert_eq!(
        CatalogPlace::of(OwnerKind::Framework)
            .installed(&s)
            .unwrap(),
        "/usr/share/freesynergy/scaffold/catalog/settings.toml"
    );
}

/// Every kind has a root, and an owner of another kind has no folder in a place.
#[test]
fn every_kind_has_a_root_and_foreign_owners_none() {
    for k in OwnerKind::ALL {
        let place = CatalogPlace::of(*k);
        assert_eq!(place.kind(), *k);
        assert!(place.root().starts_with("/usr/"));
        let own = owner(*k, "x");
        assert!(place.folder(&own).is_some());
    }
    let other = owner(OwnerKind::Module, "planning");
    assert!(
        CatalogPlace::of(OwnerKind::Program)
            .folder(&other)
            .is_none()
    );
    assert!(
        CatalogPlace::of(OwnerKind::Program)
            .installed(&other)
            .is_none()
    );
}

const TASKS: &str = r#"version = "0.1"
[[setting]]
owner = "program.tasks"
key = "program.tasks.week-start"
schema = { type = "boolean", default = true }
group = "view"
"#;

/// A file declares for its own owner only; another owner, or a file with two areas, is not "owned by" one owner.
#[test]
fn owned_by_is_exactly_the_one_owner() {
    let f = CatalogFile::parse(TASKS, "tasks").unwrap();
    assert!(f.owned_by(&owner(OwnerKind::Program, "tasks")));
    assert!(!f.owned_by(&owner(OwnerKind::Program, "other")));
    assert!(!f.owned_by(&owner(OwnerKind::Module, "tasks")));
    let two = format!(
        "{TASKS}[[setting]]\nowner = \"program.other\"\nkey = \"program.other.x\"\nschema = {{ type = \"boolean\", default = false }}\ngroup = \"view\"\n"
    );
    let g = CatalogFile::parse(&two, "two").unwrap();
    assert!(!g.owned_by(&owner(OwnerKind::Program, "tasks")));
}
