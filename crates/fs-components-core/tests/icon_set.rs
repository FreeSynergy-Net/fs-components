//! An icon set is chosen by its name from the folders (the system's and the user's), like a style.
//!
//! Pattern: none (tests). Against the public API; the folders are made under the target directory.

use std::path::{Path, PathBuf};

use fs_components_core::icon_set::{IconSetError, icon_set_names, use_icon_set};
use fs_components_styles::{FolderRegistry, Origin};

fn make(root: &Path) {
    let set = root.join("icons/lines");
    std::fs::create_dir_all(set.join("scalable/actions")).unwrap();
    std::fs::write(
        set.join("index.theme"),
        "[Icon Theme]\nName=Lines\nDirectories=scalable/actions\n\n[scalable/actions]\nSize=16\nType=Scalable\nMinSize=8\nMaxSize=512\n",
    )
    .unwrap();
    std::fs::write(
        set.join("scalable/actions/edit-copy.svg"),
        "<svg xmlns='http://www.w3.org/2000/svg'/>",
    )
    .unwrap();
}

#[test]
fn a_set_is_listed_and_chosen_by_name() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("icon-set");
    let _ = std::fs::remove_dir_all(&root);
    make(&root);
    let reg = FolderRegistry::new(&root, Origin::System);
    assert_eq!(icon_set_names(&reg), ["lines"]);
    assert_eq!(use_icon_set(&reg, &[root.join("icons")], "lines"), Ok(()));
    assert_eq!(
        use_icon_set(&reg, &[root.join("icons")], "nope"),
        Err(IconSetError::Unknown("nope".into()))
    );
    assert_eq!(
        use_icon_set(&reg, &[root.join("elsewhere")], "lines"),
        Err(IconSetError::NotInFolders("lines".into()))
    );
}
