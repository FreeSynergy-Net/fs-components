//! `PageScope`: the null object chooses nothing, the memory scope keeps and tells.

use std::sync::{Arc, Mutex};

use fs_components_form::page_scope::{MemoryScope, NoScope, PageScope};

type Heard = Vec<(String, Option<String>)>;

#[test]
fn no_scope_never_chooses_and_never_tells() {
    let scope = NoScope;
    let told = Arc::new(Mutex::new(0));
    let t = Arc::clone(&told);
    let _keep = scope.listen(Arc::new(move |_, _| *t.lock().unwrap() += 1));
    scope.choose("boards", Some("urn:b1"));
    assert_eq!(scope.chosen("boards"), None);
    assert_eq!(*told.lock().unwrap(), 0);
}

#[test]
fn memory_scope_keeps_the_choice_per_scope() {
    let scope = MemoryScope::default();
    scope.choose("boards", Some("urn:b1"));
    scope.choose("calendars", Some("urn:c1"));
    assert_eq!(scope.chosen("boards").as_deref(), Some("urn:b1"));
    assert_eq!(scope.chosen("calendars").as_deref(), Some("urn:c1"));
    scope.choose("boards", None);
    assert_eq!(scope.chosen("boards"), None);
    assert_eq!(scope.chosen("calendars").as_deref(), Some("urn:c1"));
}

#[test]
fn listeners_hear_each_change_once_and_clones_share() {
    let scope = MemoryScope::default();
    let heard: Arc<Mutex<Heard>> = Arc::default();
    let h = Arc::clone(&heard);
    let _keep = scope.listen(Arc::new(move |s, v| {
        h.lock().unwrap().push((s.to_owned(), v.map(str::to_owned)));
    }));
    let other = scope.clone();
    other.choose("boards", Some("urn:b1"));
    other.choose("boards", Some("urn:b1")); // same choice: nothing to tell
    scope.choose("boards", None);
    assert_eq!(
        *heard.lock().unwrap(),
        vec![
            ("boards".to_owned(), Some("urn:b1".to_owned())),
            ("boards".to_owned(), None)
        ]
    );
}

#[test]
fn a_dropped_subscription_hears_nothing_more_and_a_listener_may_call_the_scope() {
    let scope = MemoryScope::default();
    let told = Arc::new(Mutex::new(0));
    let (t, again) = (Arc::clone(&told), scope.clone());
    let guard = scope.listen(Arc::new(move |s, _| {
        *t.lock().unwrap() += 1;
        // the listener reads and even chooses inside the call: no lock is held
        let _ = again.chosen(s);
        again.choose("other", Some("urn:o"));
    }));
    scope.choose("boards", Some("urn:b1"));
    assert_eq!(*told.lock().unwrap(), 2); // "boards", then its own "other"
    drop(guard);
    scope.choose("boards", Some("urn:b2"));
    assert_eq!(*told.lock().unwrap(), 2);
}
