//! The phone's gear database is the lab's findings tree. [M45 P5]
//!
//! `crates/app/gear_db.json` is what the app bundles into each build (the M45 plan's C5), and
//! `golf-lab gear-bundle` makes it of the committed tree, `gear/findings/`. Two copies of one
//! database drift unless something holds them together, so this pins that the committed file is
//! **exactly** what `gear-bundle` would make of the committed tree with the file as its previous
//! copy: a tree changed without a bundle, a bundle edited by hand, or a finding `gear-check`
//! refuses (its raw folder gone, say) all fail here, and the fix is to run `golf-lab gear-bundle`.
//!
//! Before the tree is seeded (P6) there is no `gear/` folder at all, since git keeps no empty
//! folder, and the store reads that as no findings, so the committed bundle is the empty
//! database at revision 0.
//!
//! The second pin is `storage::findings::newer`'s one error, a bundled copy that does not read
//! (P4): the copy the build carries is read as the phone reads it, with no pushed copy beside it.

use std::path::Path;

use storage::findings::{newer, Origin};

const COMMITTED: &str = include_str!("../gear_db.json");

#[test]
fn the_committed_bundle_is_what_gear_bundle_makes_of_the_tree() {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../gear");
    let made = golf_lab::gear::bundle_of_tree(&tree, Some(COMMITTED))
        .unwrap_or_else(|why| panic!("gear-bundle refuses the committed tree: {why}"));
    assert!(
        !made.write,
        "crates/app/gear_db.json is not what `golf-lab gear-bundle` makes of gear/ (it would \
         write revision {} with {} findings): run `golf-lab gear-bundle` and commit the bundle with \
         the tree",
        made.database.revision,
        made.database.findings.len()
    );
    assert_eq!(made.text, COMMITTED);
}

#[test]
fn the_committed_bundle_reads_as_the_phone_reads_it() {
    let nowhere = tempfile::tempdir().unwrap();
    let read = newer(COMMITTED, &nowhere.path().join("findings.json"))
        .unwrap_or_else(|error| panic!("the bundled gear database does not read: {error}"));
    assert_eq!(read.origin, Origin::Bundled);
    assert_eq!(read.passed_over, None);
    assert_eq!(golf_lab::gear::bundle_text(&read.database), COMMITTED);
}
