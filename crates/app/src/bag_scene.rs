//! The bag screen's scene, filled: what `crates/gear` is handed from the golfer's files, the meshes
//! it builds kept in the cache, and every word the screen shows about them. [M45 P24]
//!
//! Outside `api` because the codegen binds what is `pub` there (rule 7). It adds no store and no
//! geometry: the bag and the gear file are read through `BagStore` and `GearStore` (tolerant reads,
//! as every screen's), which club is which is `analysis::gear`'s, every mesh and placement is
//! `gear::Scene`'s and `gear::Shelf`'s, and this holds what goes in, the cache and the words.
//!
//! # What is drawn from what
//!
//! - **The clubs in the bag** are the bag's live entries, each in its finding's look for the variant
//!   chosen (the entry's `SlotLink`, `Finding::appearance_for`), or plain for a club with no link or
//!   whose finding the database read does not hold, since a colour from anywhere else would be a
//!   claim (ADR-010 §2). Each is named by its in-bag stint's key (P21's finding 7), the live entry,
//!   and dated from the stint's first entry, so a club the golfer said was the one already in the
//!   slot keeps the date it first went in.
//! - **The bag and the ball in play** are the gear file's, drawn from their findings, and drawn
//!   plain (`gear::TYPICAL_BAG_TYPE`'s bag, `GolfBall::typical`) when none is chosen or the database
//!   read does not hold it, which the screen is told in one line, since a plain bag under a golfer
//!   who chose theirs would otherwise read as a wrong one.
//! - **The shelf** is `analysis::gear::past_clubs` (bag order, oldest first within a slot, a club
//!   joined to the one in the bag left off), each club drawn from the entry that stands for it, and
//!   the balls no longer in play, oldest first. **A ball whose window ended as it began is not on
//!   it**: it was chosen and replaced at the same instant, so it was played for no instant and its
//!   own view would hold nothing, where every club on the shelf was in the bag for a while.
//!
//! # The cache
//!
//! `gear` builds every mesh on every call, because the bag's rest and each head's face frame exist
//! only from a build and the layout needs both (P20's finding 6). What is kept is the file: each
//! node's `.gmesh` is written to its `gear::cache_path` only when no file is there, through a `.tmp`
//! beside it and a rename (`crate::drill::write_file`), so Swift never reads half a mesh and **a
//! second call writes no file**. The name is the hash of what the mesh was built from and the
//! directory is `gear::MESH_VERSION`, so a file there is never stale (C18), and two nodes of one
//! mesh (a club on the shelf whose twin is in the bag) share one file. The writes are one call at a
//! time in this process, because the bridge may run two calls at once and two writers of one
//! `.tmp` would rename each other's file away. The cache is never exported (`gear::cache_path`'s
//! doc): a mesh is rebuilt from facts the export carries.
//!
//! # A scanned head [M45 P37]
//!
//! A club, in the bag or on the shelf, whose fitted scan the golfer chose to draw has that scan on
//! its head node ([`GearNodeView::scan`]), placed inside the node by its fit on the face frame the
//! scene drew the head with, so it stands on the shaft wherever the node is placed, and a line in
//! its [`SceneClubView::scan`]. The head's mesh is still made and named, so Swift has a head to draw
//! when the scan will not load, and taps, the framing and the face map find the node by the same
//! name. `crate::scan`'s module doc says which scan is a club's.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use ::gear::{
    write_gmesh, BagInput, BallInput, ClubInput, Mesh, Paint, Scene, SceneInput, Shelf,
    ShelfBallInput, ShelfClubInput, ShelfInput, ShelfPart, Transform, UndrawnPart, Words,
    MOST_CLUBS, TYPICAL_BAG_TYPE,
};
use analysis::gear::{past_clubs, stints, Stint};
use contracts::bag::{Bag, BagEntry};
use contracts::gear::{Appearance, BallStint, Colour, EntryKey, Finish, PlayerGear};
use contracts::golfer::Handedness;
use storage::findings::GearDatabase;

use crate::api::gear::{
    BagSceneView, GearFinish, GearNodeView, GearPaintView, GearScanView, GearWordsView,
    SceneClubView, SceneGearView,
};
use crate::drill::write_file;
use crate::gear::{bag_type_words, chosen_view, database, stores};
use crate::scan;

/// The line under a ball chosen from a finding the database read does not hold, or a variant it
/// does not sell: the scene draws a plain one. The ball view says it too (M45 P27).
pub(crate) const PLAIN_BALL: &str = "A plain ball is drawn in its place";

/// The bag screen's line for the control that sets which hand the clubs are drawn for (M45 P45b).
fn hand_line(hand: Handedness) -> String {
    match hand {
        Handedness::Right => "Clubs drawn right-handed".to_string(),
        Handedness::Left => "Clubs drawn left-handed".to_string(),
    }
}

/// One cache write at a time in this process (the module doc's *The cache*).
static CACHING: Mutex<()> = Mutex::new(());

/// `bag_scene`'s body.
pub(crate) fn view(root: &str, player_id: &str) -> Result<BagSceneView, String> {
    let database = database(root)?;
    let (bags, gears) = stores(root);
    let bag = bags.get(player_id);
    let gear = gears.get(player_id);
    let gear = gear.as_ref();

    // The clubs in the bag, each with the stint it is the live entry of.
    let in_bag: Vec<(Stint, &BagEntry)> = bag
        .iter()
        .flat_map(|bag| {
            bag.club_ids().into_iter().filter_map(move |club| {
                let stint = stints(bag, gear, club).into_iter().find(Stint::in_bag)?;
                Some((stint, &bag.entries[&club]))
            })
        })
        .collect();
    let shelved: Vec<(Stint, &BagEntry)> = bag
        .iter()
        .flat_map(|bag| {
            past_clubs(bag, gear)
                .into_iter()
                .filter_map(move |stint| Some((stint.clone(), entry_of(bag, stint.key())?)))
        })
        .collect();
    let bag_choice = gear.and_then(|gear| gear.bag.as_ref());
    let bag_input = bag_choice.and_then(|chosen| {
        BagInput::from_finding(database.get(&chosen.finding_id)?, chosen.variant.as_deref())
    });
    let in_play = gear.and_then(PlayerGear::ball_in_play);
    let past_balls: Vec<&BallStint> = gear
        .iter()
        .flat_map(|gear| &gear.balls)
        .filter(|ball| ball.to.is_some_and(|to| ball.from < to))
        .collect();

    // The player's hand, right when the gear file does not say (M45 P45b). Every club is drawn
    // for it; the bag and the ball are not.
    let hand = gear
        .map(|gear| gear.handedness)
        .unwrap_or(Handedness::Right);
    let scene = Scene::build_for(
        &SceneInput {
            bag: bag_input.clone(),
            clubs: in_bag
                .iter()
                .map(|(stint, entry)| club_input(&database, gear, stint.key(), entry))
                .collect(),
            ball: in_play.and_then(|ball| ball_input(&database, ball)),
        },
        Path::new(root),
        hand,
    )
    .map_err(|refused| refused.to_string())?;
    let shelf = Shelf::build_for(
        &ShelfInput {
            clubs: shelved
                .iter()
                .map(|(stint, entry)| ShelfClubInput {
                    recorded_at: stint.key().recorded_at,
                    club: club_input(&database, gear, stint.key(), entry),
                })
                .collect(),
            balls: past_balls
                .iter()
                .map(|ball| ShelfBallInput {
                    from: ball.from,
                    ball: ball_input(&database, ball),
                })
                .collect(),
        },
        Path::new(root),
        hand,
    )
    .map_err(|refused| refused.to_string())?;

    keep(
        scene
            .nodes
            .iter()
            .map(|node| (&node.gmesh, &node.mesh))
            .chain(shelf.nodes.iter().map(|node| (&node.gmesh, &node.mesh))),
    )?;

    // Each head drawn from the golfer's scan, by its node's name (the module doc's *A scanned
    // head*).
    let mut scanned: BTreeMap<&str, (GearScanView, String)> = BTreeMap::new();
    for (stint, _) in &in_bag {
        let drawn = scene.clubs.iter().find(|drawn| drawn.club == stint.club());
        if let (Some(drawn), Some(chosen)) = (drawn, scan::active_for(gear, stint)) {
            let view = scan::drawn_as(root, chosen, &drawn.face);
            scanned.insert(&drawn.head_node, (view, scan::drawn_line(chosen)));
        }
    }
    for (stint, _) in &shelved {
        let key = stint.key();
        let drawn = shelf
            .clubs
            .iter()
            .find(|drawn| (drawn.club, drawn.recorded_at) == (key.club, key.recorded_at));
        if let (Some(drawn), Some(chosen)) = (drawn, scan::active_for(gear, stint)) {
            let view = scan::drawn_as(root, chosen, &drawn.face);
            scanned.insert(&drawn.head_node, (view, scan::drawn_line(chosen)));
        }
    }
    let scan_of = |node: &str| scanned.get(node).map(|(view, _)| view.clone());
    let scan_line = |node: Option<&String>| {
        node.and_then(|node| scanned.get(node.as_str()))
            .map(|(_, line)| line.clone())
    };

    let mut nodes: Vec<GearNodeView> = scene
        .nodes
        .iter()
        .map(|node| GearNodeView {
            name: node.name.clone(),
            gmesh: node.gmesh.display().to_string(),
            paints: paints(&node.paints),
            words: words(&node.words),
            in_bag: node.in_bag.as_ref().map(matrix),
            fanned: Some(matrix(&node.fanned)),
            shelved: None,
            scan: scan_of(&node.name),
        })
        .collect();
    nodes.extend(shelf.nodes.iter().map(|node| GearNodeView {
        name: node.name.clone(),
        gmesh: node.gmesh.display().to_string(),
        paints: paints(&node.paints),
        words: words(&node.words),
        in_bag: None,
        fanned: None,
        shelved: Some(matrix(&node.shelved)),
        scan: scan_of(&node.name),
    }));

    let undrawn = |part: UndrawnPart| {
        scene
            .undrawn
            .iter()
            .find(|undrawn| undrawn.part == part)
            .map(|undrawn| undrawn.why.as_str())
    };
    let bag_drawn = scene.node(Scene::BAG).is_some();
    let carried = bag_view(
        &database,
        gear,
        bag_input.is_some(),
        undrawn(UndrawnPart::Bag),
    );
    let played = match in_play {
        Some(ball) => ball_view(
            &database,
            ball,
            scene.node(Scene::BALL).map(|node| node.name.clone()),
            undrawn(UndrawnPart::Ball),
        ),
        None => SceneGearView {
            title: "No ball chosen".to_string(),
            from: None,
            dates: None,
            node: scene.node(Scene::BALL).map(|node| node.name.clone()),
            note: Some(match undrawn(UndrawnPart::Ball) {
                Some(why) => not_drawn(why),
                None => "A plain ball is drawn until you choose yours".to_string(),
            }),
        },
    };

    let clubs = in_bag
        .iter()
        .map(|(stint, entry)| {
            let club = stint.club();
            let drawn = scene.clubs.iter().find(|drawn| drawn.club == club);
            let in_the_mouth = drawn
                .and_then(|drawn| scene.node(&drawn.head_node))
                .is_some_and(|node| node.in_bag.is_some());
            let note = match (drawn, undrawn(UndrawnPart::Club(club))) {
                (None, why) => Some(not_drawn(why.unwrap_or_default())),
                (Some(_), _) if bag_drawn && !in_the_mouth => Some(format!(
                    "A bag holds {MOST_CLUBS} clubs, so this one stands only in the row"
                )),
                (Some(_), _) => None,
            };
            SceneClubView {
                club: club.as_str().to_string(),
                recorded_at: stint.key().recorded_at.to_string(),
                title: club_title(&database, gear, stint.key(), entry),
                dates: club_dates(stint),
                head_node: drawn.map(|drawn| drawn.head_node.clone()),
                shaft_node: drawn.map(|drawn| drawn.shaft_node.clone()),
                note,
                scan: scan_line(drawn.map(|drawn| &drawn.head_node)),
            }
        })
        .collect();
    let shelf_clubs = shelved
        .iter()
        .map(|(stint, entry)| {
            let key = stint.key();
            let drawn = shelf
                .clubs
                .iter()
                .find(|drawn| (drawn.club, drawn.recorded_at) == (key.club, key.recorded_at));
            let why = shelf.undrawn.iter().find_map(|undrawn| {
                (undrawn.part == ShelfPart::Club(key.club, key.recorded_at))
                    .then_some(undrawn.why.as_str())
            });
            SceneClubView {
                club: key.club.as_str().to_string(),
                recorded_at: key.recorded_at.to_string(),
                title: club_title(&database, gear, key, entry),
                dates: club_dates(stint),
                head_node: drawn.map(|drawn| drawn.head_node.clone()),
                shaft_node: drawn.map(|drawn| drawn.shaft_node.clone()),
                note: drawn.is_none().then(|| not_drawn(why.unwrap_or_default())),
                scan: scan_line(drawn.map(|drawn| &drawn.head_node)),
            }
        })
        .collect();
    let shelf_balls = past_balls
        .iter()
        .map(|ball| {
            let drawn = shelf.balls.iter().find(|drawn| drawn.from == ball.from);
            let why = shelf.undrawn.iter().find_map(|undrawn| {
                (undrawn.part == ShelfPart::Ball(ball.from)).then_some(undrawn.why.as_str())
            });
            ball_view(&database, ball, drawn.map(|drawn| drawn.node.clone()), why)
        })
        .collect();

    Ok(BagSceneView {
        player_id: player_id.to_string(),
        handedness: hand.into(),
        hand_line: hand_line(hand),
        nodes,
        bag: carried,
        ball: played,
        clubs,
        shelf_clubs,
        shelf_balls,
    })
}

/// The retired entry a shelf stint's key names. Every entry of a stint `past_clubs` gave is
/// retired, so this finds one in any bag `BagStore` wrote.
fn entry_of(bag: &Bag, key: EntryKey) -> Option<&BagEntry> {
    bag.retired_for(key.club)
        .into_iter()
        .find(|entry| entry.recorded_at == key.recorded_at)
}

/// The club a key handed back from this screen names: the stint holding that entry, in the bag or
/// on the shelf. An earlier entry the golfer joined to the club in the bag opens that club, since
/// the two are one club with one history (P21's finding 7). [M45 P25]
pub(crate) fn stint_named(bag: &Bag, gear: Option<&PlayerGear>, key: EntryKey) -> Option<Stint> {
    stints(bag, gear, key.club)
        .into_iter()
        .find(|stint| stint.keys().contains(&key))
}

/// The entry a key names, the bag's live one or a retired one. [M45 P25]
pub(crate) fn entry_named(bag: &Bag, key: EntryKey) -> Option<&BagEntry> {
    bag.entries
        .get(&key.club)
        .filter(|entry| entry.recorded_at == key.recorded_at)
        .or_else(|| entry_of(bag, key))
}

/// The look an entry was chosen in, or a plain one (the module doc's first list).
pub(crate) fn look_of(
    database: &GearDatabase,
    gear: Option<&PlayerGear>,
    key: EntryKey,
) -> Appearance {
    gear.and_then(|gear| gear.link_for(key))
        .and_then(|link| {
            database
                .get(&link.finding_id)?
                .appearance_for(link.variant.as_deref())
        })
        .unwrap_or_default()
}

fn club_input(
    database: &GearDatabase,
    gear: Option<&PlayerGear>,
    key: EntryKey,
    entry: &BagEntry,
) -> ClubInput {
    ClubInput {
        spec: entry.spec.clone(),
        appearance: look_of(database, gear, key),
    }
}

/// The ball a ball stint names, as the scene draws it, or `None` when the database read does not hold
/// its finding or its variant, which draws a plain ball. `pub(crate)` for the ball view (M45 P27).
pub(crate) fn ball_input(database: &GearDatabase, ball: &BallStint) -> Option<BallInput> {
    BallInput::from_finding(database.get(&ball.finding_id)?, ball.variant.as_deref())
}

/// Every node's mesh at its cache path, written only where no file is (the module doc's *The
/// cache*), each path once.
fn keep<'a>(nodes: impl Iterator<Item = (&'a PathBuf, &'a Mesh)>) -> Result<(), String> {
    let _one_at_a_time = CACHING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut seen = BTreeSet::new();
    for (path, mesh) in nodes {
        if !seen.insert(path) || path.exists() {
            continue;
        }
        let bytes = write_gmesh(mesh).map_err(|refused| {
            format!("a mesh for {} cannot be written: {refused}", path.display())
        })?;
        write_file(path, &bytes)
            .map_err(|failed| format!("could not keep a mesh at {}: {failed}", path.display()))?;
    }
    Ok(())
}

/// [`Transform::matrix`] row by row, as [`GearNodeView`]'s doc says Swift reads it.
pub(crate) fn matrix(place: &Transform) -> Vec<f64> {
    place.matrix().into_iter().flatten().collect()
}

fn rgb(colour: Option<&Colour>) -> Option<Vec<i64>> {
    colour.map(|colour| colour.rgb().into_iter().map(i64::from).collect())
}

fn paints(paints: &[Paint]) -> Vec<GearPaintView> {
    paints
        .iter()
        .map(|paint| GearPaintView {
            material: paint.material.clone(),
            rgb: rgb(paint.colour.as_ref()),
            finish: paint.finish.map(|finish| match finish {
                Finish::Chrome => GearFinish::Chrome,
                Finish::Satin => GearFinish::Satin,
                Finish::Black => GearFinish::Black,
                Finish::Raw => GearFinish::Raw,
            }),
        })
        .collect()
}

fn words(words: &[Words]) -> Vec<GearWordsView> {
    words
        .iter()
        .map(|words| GearWordsView {
            group: words.region.group.to_string(),
            text: words.text.clone(),
            rgb: rgb(words.colour.as_ref()),
            uv_min: words.region.uv_min.to_vec(),
            uv_max: words.region.uv_max.to_vec(),
            width_mm: words.region.width_mm,
            height_mm: words.region.height_mm,
        })
        .collect()
}

pub(crate) fn not_drawn(why: &str) -> String {
    format!("Not drawn: {why}")
}

/// A chosen thing's title with its variant's name after it, `PING Hoofer 14, Navy/Grey`.
pub(crate) fn chosen_title(
    database: &GearDatabase,
    finding_id: &str,
    variant: Option<&str>,
) -> String {
    let chosen = chosen_view(database, finding_id, variant);
    match chosen.variant_name {
        Some(name) => format!("{}, {name}", chosen.title),
        None => chosen.title,
    }
}

/// What a club was chosen as, or for one with no link (typed in on the phone, or declared at the
/// lab from the catalogue), what its own spec says it is: its maker and model where it names them,
/// else its loft.
pub(crate) fn club_title(
    database: &GearDatabase,
    gear: Option<&PlayerGear>,
    key: EntryKey,
    entry: &BagEntry,
) -> String {
    if let Some(link) = gear.and_then(|gear| gear.link_for(key)) {
        return chosen_title(database, &link.finding_id, link.variant.as_deref());
    }
    let spec = &entry.spec;
    let named: Vec<&str> = [spec.make.trim(), spec.model.trim()]
        .into_iter()
        .filter(|word| !word.is_empty())
        .collect();
    match (named.is_empty(), spec.model_year, spec.loft_deg) {
        (false, Some(year), _) => format!("{} ({year})", named.join(" ")),
        (false, None, _) => named.join(" "),
        (true, _, Some(loft)) => format!("Typed in at {loft}°"),
        (true, _, None) => "Typed in, with no loft".to_string(),
    }
}

/// When a club was in the bag: from its first entry, and for a club that has left, to its last
/// entry's end.
fn club_dates(stint: &Stint) -> String {
    let entries = stint.entries();
    let since = entries
        .iter()
        .map(|entry| entry.from)
        .min()
        .map(|at| at.date_ymd())
        .unwrap_or_default();
    match entries.iter().map(|entry| entry.to).max().flatten() {
        Some(to) if !stint.in_bag() => format!("In the bag {since} to {}", to.date_ymd()),
        _ => format!("In the bag since {since}"),
    }
}

fn bag_view(
    database: &GearDatabase,
    gear: Option<&PlayerGear>,
    held: bool,
    undrawn: Option<&str>,
) -> SceneGearView {
    let chosen = gear.and_then(|gear| gear.bag.as_ref());
    let plain = bag_type_words(TYPICAL_BAG_TYPE);
    let note = match (undrawn, chosen, held) {
        (Some(why), _, _) => Some(format!(
            "Not drawn, so the clubs stand only in the row: {why}"
        )),
        (None, None, _) => Some(format!("A plain {plain} is drawn until you choose yours")),
        (None, Some(_), false) => Some(format!("A plain {plain} is drawn in its place")),
        (None, Some(_), true) => None,
    };
    SceneGearView {
        title: chosen.map_or_else(
            || "No bag chosen".to_string(),
            |bag| chosen_title(database, &bag.finding_id, bag.variant.as_deref()),
        ),
        from: None,
        dates: None,
        node: undrawn.is_none().then(|| Scene::BAG.to_string()),
        note,
    }
}

/// A ball chosen, in play or on the shelf.
fn ball_view(
    database: &GearDatabase,
    ball: &BallStint,
    node: Option<String>,
    undrawn: Option<&str>,
) -> SceneGearView {
    let held = ball_input(database, ball).is_some();
    let note = match (undrawn, held) {
        (Some(why), _) => Some(not_drawn(why)),
        (None, false) => Some(PLAIN_BALL.to_string()),
        (None, true) => None,
    };
    SceneGearView {
        title: chosen_title(database, &ball.finding_id, ball.variant.as_deref()),
        from: Some(ball.from.to_string()),
        dates: Some(ball_dates(ball)),
        node,
        note,
    }
}

/// When a ball was in play: `In play since 2026-11-04`, or `Played 2026-01-04 to 2026-11-04`.
/// `pub(crate)` for the ball view (M45 P27), which is titled as the bag screen names the ball.
pub(crate) fn ball_dates(ball: &BallStint) -> String {
    match ball.to {
        None => format!("In play since {}", ball.from.date_ymd()),
        Some(to) => format!("Played {} to {}", ball.from.date_ymd(), to.date_ymd()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Swift builds its matrix from these sixteen numbers in this order, so the order is the
    /// contract: the translation is the fourth, eighth and twelfth, and the last row is `0 0 0 1`.
    #[test]
    fn a_placement_crosses_row_by_row_with_the_translation_in_the_fourth_column() {
        let place = Transform::translation(::gear::V3::new(1.0, 2.0, 3.0));
        assert_eq!(
            matrix(&place),
            [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 2.0, 0.0, 0.0, 1.0, 3.0, 0.0, 0.0, 0.0, 1.0]
        );
    }

    #[test]
    fn a_colour_crosses_as_its_three_channels() {
        let colour = Colour::parse("#1f2a44").unwrap();
        assert_eq!(rgb(Some(&colour)), Some(vec![0x1f, 0x2a, 0x44]));
        assert_eq!(rgb(None), None);
    }
}
