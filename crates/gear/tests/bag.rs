//! The bag (the M45 plan's P18), measured off the mesh: looking straight down into the mouth, the
//! openings the floor shows between the dividers and the cuff are the spec's divider count, for
//! every shape and every count drawn, and for the committed PING Hoofer 14. Each club stands at the
//! mouth in an opening, clear of its walls. A bag on legs rests on the back of its base and its two
//! feet, and stands. The pockets, the straps and the legs are drawn as the spec counts them, the
//! ball sits in its pocket with its top half showing, and the maker's name has a patch across the
//! collar's front. Every bag is a set of closed, sound solids inside C19's budget. [M45 P18]

mod common;

use std::collections::{HashMap, VecDeque};
use std::path::Path;

use common::{assert_sound, group_alone, group_points, group_triangles, groups_alone, ray_hits};
use contracts::gear::{BagSpec, BagType};
use gear::{
    read_gmesh, write_gmesh, DrawnBag, GolfBag, LetteringRole, Mesh, MeshError, Transform,
    BAG_TRIANGLES, DIVIDER_RANGE, MOST_CLUBS, MOST_POCKETS_DRAWN, STAND_LEAN_DEG, V3,
};

const TYPES: [BagType; 4] = [
    BagType::Stand,
    BagType::Cart,
    BagType::Carry,
    BagType::TourStaff,
];

const fn bag(
    bag_type: BagType,
    dividers: Option<i64>,
    pockets: Option<i64>,
    straps: Option<i64>,
    stand_legs: Option<bool>,
) -> GolfBag {
    GolfBag {
        bag_type,
        dividers,
        pockets,
        straps,
        stand_legs,
    }
}

/// Each shape at its typical figures, with the fewest of everything, and with the most.
fn spread(bag_type: BagType) -> Vec<(&'static str, GolfBag)> {
    vec![
        ("typical", GolfBag::typical(bag_type)),
        (
            "fewest",
            bag(bag_type, Some(1), Some(0), Some(0), Some(false)),
        ),
        (
            "most",
            bag(bag_type, Some(15), Some(17), Some(2), Some(true)),
        ),
    ]
}

/// The mouth seen from straight above, every `STEP` mm: which group's upward face is highest over
/// each point. The floor of an opening is the lining showing past everything above it, so the
/// open points are those whose highest face is the lining's.
const STEP: f64 = 1.0;

struct TopDown {
    x0: f64,
    z0: f64,
    nx: usize,
    nz: usize,
    open: Vec<bool>,
}

impl TopDown {
    fn of(mesh: &Mesh) -> TopDown {
        let lining = group_points(mesh, GolfBag::LINING);
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for p in &lining {
            lo = (lo.0.min(p.x), lo.1.min(p.z));
            hi = (hi.0.max(p.x), hi.1.max(p.z));
        }
        let (x0, z0) = (lo.0 - 2.0, lo.1 - 2.0);
        let nx = ((hi.0 + 2.0 - x0) / STEP).ceil() as usize + 1;
        let nz = ((hi.1 + 2.0 - z0) / STEP).ceil() as usize + 1;
        let mut height = vec![f64::NEG_INFINITY; nx * nz];
        let mut top: Vec<Option<usize>> = vec![None; nx * nz];
        for (g, group) in mesh.groups.iter().enumerate() {
            let name = group.name.as_str();
            for [a, b, c] in group_triangles(mesh, name) {
                if (b - a).cross(c - a).y <= 0.0 {
                    continue;
                }
                let d = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
                if d.abs() < 1e-12 {
                    continue;
                }
                let index = |v: f64, from: f64, n: usize, up: bool| {
                    let k = (v - from) / STEP;
                    let k = if up { k.ceil() } else { k.floor() };
                    k.clamp(0.0, n as f64 - 1.0) as usize
                };
                let (i0, i1) = (
                    index(a.x.min(b.x).min(c.x), x0, nx, true),
                    index(a.x.max(b.x).max(c.x), x0, nx, false),
                );
                let (k0, k1) = (
                    index(a.z.min(b.z).min(c.z), z0, nz, true),
                    index(a.z.max(b.z).max(c.z), z0, nz, false),
                );
                for k in k0..=k1 {
                    let pz = z0 + k as f64 * STEP;
                    for i in i0..=i1 {
                        let px = x0 + i as f64 * STEP;
                        let w1 = ((px - a.x) * (c.z - a.z) - (c.x - a.x) * (pz - a.z)) / d;
                        let w2 = ((b.x - a.x) * (pz - a.z) - (px - a.x) * (b.z - a.z)) / d;
                        let w0 = 1.0 - w1 - w2;
                        if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                            continue;
                        }
                        let y = w0 * a.y + w1 * b.y + w2 * c.y;
                        let at = k * nx + i;
                        if y > height[at] {
                            height[at] = y;
                            top[at] = Some(g);
                        }
                    }
                }
            }
        }
        let floor = mesh
            .groups
            .iter()
            .position(|g| g.name == GolfBag::LINING)
            .unwrap();
        TopDown {
            x0,
            z0,
            nx,
            nz,
            open: top.iter().map(|&t| t == Some(floor)).collect(),
        }
    }

    /// The open points' connected runs (four ways): each point's opening, and each opening's size.
    fn openings(&self) -> (Vec<Option<usize>>, Vec<usize>) {
        let mut label = vec![None; self.open.len()];
        let mut sizes = Vec::new();
        for start in 0..self.open.len() {
            if !self.open[start] || label[start].is_some() {
                continue;
            }
            let id = sizes.len();
            let mut size = 0;
            let mut queue = VecDeque::from([start]);
            label[start] = Some(id);
            while let Some(at) = queue.pop_front() {
                size += 1;
                let (i, k) = (at % self.nx, at / self.nx);
                let mut near = Vec::new();
                if i > 0 {
                    near.push(at - 1);
                }
                if i + 1 < self.nx {
                    near.push(at + 1);
                }
                if k > 0 {
                    near.push(at - self.nx);
                }
                if k + 1 < self.nz {
                    near.push(at + self.nx);
                }
                for n in near {
                    if self.open[n] && label[n].is_none() {
                        label[n] = Some(id);
                        queue.push_back(n);
                    }
                }
            }
            sizes.push(size);
        }
        (label, sizes)
    }

    /// The grid point nearest `(x, z)`.
    fn at(&self, x: f64, z: f64) -> usize {
        let i = ((x - self.x0) / STEP).round() as usize;
        let k = ((z - self.z0) / STEP).round() as usize;
        k * self.nx + i
    }

    /// Whether every grid point within `radius` of `(x, z)` is open and in one opening.
    fn clear(&self, labels: &[Option<usize>], x: f64, z: f64, radius: f64) -> bool {
        let here = labels[self.at(x, z)];
        let index = |v: f64, from: f64| ((v - from) / STEP).floor() as usize;
        let (i0, i1) = (index(x - radius, self.x0), index(x + radius, self.x0) + 1);
        let (k0, k1) = (index(z - radius, self.z0), index(z + radius, self.z0) + 1);
        here.is_some()
            && (k0..=k1).all(|k| {
                (i0..=i1).all(|i| {
                    let (px, pz) = (self.x0 + i as f64 * STEP, self.z0 + k as f64 * STEP);
                    (px - x).hypot(pz - z) > radius || labels[k * self.nx + i] == here
                })
            })
    }
}

/// The pieces a group is drawn as: its triangles' vertices joined through the triangles and
/// through shared positions.
fn pieces(mesh: &Mesh, name: &str) -> usize {
    let Some(group) = mesh.group(name) else {
        return 0;
    };
    let from = group.first_index as usize;
    let indices = &mesh.indices[from..from + group.index_count as usize];
    let mut parent: HashMap<[u32; 3], [u32; 3]> = HashMap::new();
    fn root(parent: &mut HashMap<[u32; 3], [u32; 3]>, p: [u32; 3]) -> [u32; 3] {
        let mut r = p;
        while parent[&r] != r {
            r = parent[&r];
        }
        parent.insert(p, r);
        r
    }
    for t in indices.chunks_exact(3) {
        let keys = [0, 1, 2].map(|k| mesh.positions[t[k] as usize].map(f32::to_bits));
        for key in keys {
            parent.entry(key).or_insert(key);
        }
        let first = root(&mut parent, keys[0]);
        for &key in &keys[1..] {
            let other = root(&mut parent, key);
            parent.insert(other, first);
        }
    }
    let keys: Vec<[u32; 3]> = parent.keys().copied().collect();
    let mut roots: Vec<[u32; 3]> = keys.into_iter().map(|k| root(&mut parent, k)).collect();
    roots.sort_unstable();
    roots.dedup();
    roots.len()
}

/// Every position of the mesh carried by `by`.
fn carried(mesh: &Mesh, by: &Transform) -> Vec<V3> {
    mesh.positions
        .iter()
        .map(|p| by.point(V3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))))
        .collect()
}

#[test]
fn the_openings_counted_off_the_top_are_the_specs_dividers() {
    for bag_type in TYPES {
        for dividers in DIVIDER_RANGE.0..=DIVIDER_RANGE.1 {
            let mesh = bag(bag_type, Some(dividers), None, None, None)
                .mesh()
                .unwrap();
            let (_, sizes) = TopDown::of(&mesh).openings();
            assert_eq!(
                sizes.len() as i64,
                dividers,
                "{bag_type:?} with {dividers} dividers: openings of {sizes:?} mm²"
            );
            // An opening is a hole a club goes down, never a sliver left between two walls.
            let least = *sizes.iter().min().unwrap() as f64 * STEP * STEP;
            assert!(least > 300.0, "{bag_type:?} {dividers}: {sizes:?}");
        }
    }
}

#[test]
fn the_ping_hoofer_14s_finding_draws_a_fourteen_way_stand_bag_on_its_legs() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../gear/findings/bag/bag-ping-hoofer-14.json");
    let finding: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let spec: BagSpec = serde_json::from_value(finding["bag"].clone()).unwrap();
    let hoofer = GolfBag::from_spec(&spec);
    assert_eq!(hoofer.bag_type, BagType::Stand);
    let drawn = hoofer.drawn().unwrap();
    let (_, sizes) = TopDown::of(&drawn.mesh).openings();
    assert_eq!(sizes.len(), 14, "a 14-way top's openings: {sizes:?}");
    assert_eq!(pieces(&drawn.mesh, GolfBag::LEGS), 2);
    assert_eq!(pieces(&drawn.mesh, GolfBag::STRAPS), 2);
    // Seventeen pockets published, six drawn.
    assert_eq!(
        pieces(&drawn.mesh, GolfBag::POCKETS) + pieces(&drawn.mesh, GolfBag::BALL_POCKET),
        MOST_POCKETS_DRAWN as usize
    );
}

#[test]
fn every_bag_is_a_set_of_closed_sound_solids_inside_c19s_budget() {
    for bag_type in TYPES {
        for (name, golf_bag) in spread(bag_type) {
            let mesh = golf_bag.mesh().unwrap();
            assert_sound(&mesh);
            assert!(
                mesh.triangle_count() <= BAG_TRIANGLES,
                "{bag_type:?} {name}: {} triangles",
                mesh.triangle_count()
            );
            let shell = groups_alone(
                &mesh,
                &[
                    GolfBag::BASE,
                    GolfBag::BODY,
                    GolfBag::COLLAR,
                    GolfBag::LINING,
                ],
            );
            assert!(shell.is_closed(1e-3), "{bag_type:?} {name}: the shell");
            assert!(shell.volume() > 0.0, "{bag_type:?} {name}: the shell");
            let solids = [
                GolfBag::CUFF,
                GolfBag::DIVIDERS,
                GolfBag::POCKETS,
                GolfBag::BALL_POCKET,
                GolfBag::STRAPS,
                GolfBag::LEGS,
                GolfBag::FEET,
                GolfBag::STITCHING,
            ];
            for group in solids.into_iter().filter(|g| mesh.group(g).is_some()) {
                let alone = group_alone(&mesh, group);
                assert!(alone.is_closed(1e-3), "{bag_type:?} {name}: {group}");
                assert!(alone.volume() > 0.0, "{bag_type:?} {name}: {group}");
            }
            let patch = groups_alone(&mesh, &[GolfBag::MAKER_PLATE, GolfBag::MAKER_LETTERING]);
            assert!(patch.is_closed(1e-3), "{bag_type:?} {name}: the patch");
            assert!(patch.volume() > 0.0, "{bag_type:?} {name}: the patch");
        }
    }
}

#[test]
fn a_bag_on_legs_rests_on_its_base_and_both_feet_and_stands() {
    for bag_type in TYPES {
        let DrawnBag { mesh, rest, .. } =
            bag(bag_type, None, None, None, Some(true)).drawn().unwrap();
        let ground = carried(&mesh, &rest);
        let lowest = ground.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        assert!(lowest > -1e-3, "{bag_type:?}: {lowest} below the ground");
        let lowest_of = |names: &[&str]| -> Vec<V3> {
            let group = groups_alone(&mesh, names);
            let points = carried(&group, &rest);
            let used: Vec<V3> = group.indices.iter().map(|&i| points[i as usize]).collect();
            let least = used.iter().map(|p| p.y).fold(f64::MAX, f64::min);
            assert!(
                least.abs() < 1e-3,
                "{bag_type:?} {names:?}: {least} off the ground"
            );
            used.into_iter().filter(|p| p.y < 1e-3).collect()
        };
        let base = lowest_of(&[GolfBag::BASE]);
        let contact = base.iter().fold(V3::ZERO, |s, &p| s + p) * (1.0 / base.len() as f64);
        let feet: Vec<V3> = lowest_of(&[GolfBag::FEET]);
        let (left, right): (Vec<V3>, Vec<V3>) = feet.iter().partition(|p| p.x < 0.0);
        assert!(
            !left.is_empty() && !right.is_empty(),
            "{bag_type:?}: {feet:?}"
        );
        let (left, right) = (left[0], right[0]);
        // The feet stand behind the base, toward the back the bag leans to.
        assert!(left.z < contact.z - 100.0 && right.z < contact.z - 100.0);
        // It leans back by the lean: its axis, carried, is the lean off upright.
        let axis = rest.direction(V3::Y);
        let leaning = axis.y.acos().to_degrees();
        assert!((leaning - STAND_LEAN_DEG).abs() < 1e-9 && axis.z < 0.0);
        // And it stands: its weight, taken as its solids' volume, falls inside the three contacts.
        let (mut volume, mut moment) = (0.0, V3::ZERO);
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| ground[t[k] as usize]);
            let v = a.dot(b.cross(c)) / 6.0;
            volume += v;
            moment = moment + (a + b + c) * (v / 4.0);
        }
        let centre = moment * (1.0 / volume);
        let side = |p: V3, q: V3| (q.x - p.x) * (centre.z - p.z) - (q.z - p.z) * (centre.x - p.x);
        let turns = [side(contact, left), side(left, right), side(right, contact)];
        assert!(
            turns.iter().all(|&s| s > 0.0) || turns.iter().all(|&s| s < 0.0),
            "{bag_type:?}: its weight at {centre:?} falls outside {contact:?}, {left:?}, {right:?}"
        );
    }
    // A bag with no legs stands upright on its flat foot, and nothing is below it.
    for bag_type in TYPES {
        let DrawnBag { mesh, rest, .. } = bag(bag_type, None, None, None, Some(false))
            .drawn()
            .unwrap();
        assert_eq!(rest, Transform::IDENTITY);
        let lowest = mesh.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        assert_eq!(lowest, 0.0, "{bag_type:?}");
        let on_ground = group_points(&mesh, GolfBag::BASE)
            .iter()
            .filter(|p| p.y == 0.0)
            .count();
        assert!(
            on_ground > 50,
            "{bag_type:?}: {on_ground} points on the ground"
        );
    }
}

#[test]
fn pockets_straps_and_legs_are_drawn_as_the_spec_counts_them() {
    for bag_type in TYPES {
        for pockets in 0..=8 {
            let mesh = bag(bag_type, None, Some(pockets), None, None)
                .mesh()
                .unwrap();
            let drawn = pieces(&mesh, GolfBag::POCKETS) + pieces(&mesh, GolfBag::BALL_POCKET);
            assert_eq!(
                drawn as i64,
                pockets.min(MOST_POCKETS_DRAWN),
                "{bag_type:?}: {pockets}"
            );
            assert_eq!(
                pieces(&mesh, GolfBag::BALL_POCKET),
                usize::from(pockets > 0)
            );
        }
        for straps in 0..=2 {
            let mesh = bag(bag_type, None, None, Some(straps), None)
                .mesh()
                .unwrap();
            assert_eq!(
                pieces(&mesh, GolfBag::STRAPS) as i64,
                straps,
                "{bag_type:?}"
            );
        }
        for legs in [false, true] {
            let mesh = bag(bag_type, None, None, None, Some(legs)).mesh().unwrap();
            assert_eq!(pieces(&mesh, GolfBag::LEGS), 2 * usize::from(legs));
            assert_eq!(pieces(&mesh, GolfBag::FEET), 2 * usize::from(legs));
        }
    }
}

#[test]
fn each_club_stands_at_the_mouth_in_an_opening_clear_of_its_walls() {
    // A club stands head up, so what passes the mouth is its shaft near the head, about 9 mm
    // across. Six millimetres clear of every wall is the shaft and a little room, and twelve
    // between two clubs is two such halves: their shafts never touch at the mouth. (Their heads,
    // above it, crowd each other, as a real bag's do.)
    const CLEAR_MM: f64 = 6.0;
    for bag_type in TYPES {
        for dividers in [1, 2, 4, 5, 9, 14, 15] {
            let golf_bag = bag(bag_type, Some(dividers), None, None, None);
            let top = TopDown::of(&golf_bag.mesh().unwrap());
            let (labels, sizes) = top.openings();
            for clubs in [1, 3, 7, 13, 14] {
                let slots = golf_bag.mouth_slots(clubs).unwrap();
                assert_eq!(slots.len(), clubs);
                for s in &slots {
                    assert_eq!(s.y, golf_bag.mouth_y_mm());
                    assert!(
                        top.clear(&labels, s.x, s.z, CLEAR_MM),
                        "{bag_type:?} {dividers} with {clubs}: a slot at ({}, {}) is not clear",
                        s.x,
                        s.z
                    );
                }
                for (i, a) in slots.iter().enumerate() {
                    for b in &slots[i + 1..] {
                        let apart = (a.x - b.x).hypot(a.z - b.z);
                        assert!(
                            apart > 2.0 * CLEAR_MM,
                            "{bag_type:?} {dividers} {clubs}: {apart} mm"
                        );
                    }
                }
                // As many openings as clubs, or more: one club to an opening, back to front.
                let opening = |s: &V3| labels[top.at(s.x, s.z)].unwrap();
                let mut seen: Vec<usize> = slots.iter().map(opening).collect();
                if clubs <= sizes.len() {
                    seen.dedup();
                    assert_eq!(seen.len(), clubs, "{bag_type:?} {dividers} {clubs}");
                } else {
                    seen.sort_unstable();
                    seen.dedup();
                    assert_eq!(seen.len(), sizes.len(), "{bag_type:?} {dividers} {clubs}");
                }
                let first_back = slots.first().unwrap().z <= slots.last().unwrap().z;
                assert!(first_back, "{bag_type:?} {dividers} {clubs}: back to front");
            }
        }
    }
}

#[test]
fn the_ball_sits_in_its_pocket_with_its_top_half_showing() {
    const RADIUS: f64 = 42.67 / 2.0;
    for bag_type in TYPES {
        let drawn = GolfBag::typical(bag_type).drawn().unwrap();
        let centre = drawn.ball.unwrap().point(V3::ZERO);
        let cup = group_points(&drawn.mesh, GolfBag::BALL_POCKET);
        // Nothing of the cup or of the bag is inside the ball.
        for p in &drawn.mesh.positions {
            let p = V3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
            assert!(
                (p - centre).length() >= RADIUS - 1e-3,
                "{bag_type:?}: {p:?}"
            );
        }
        // The cup holds it from below, and its rim is at about the ball's middle.
        let under = ray_hits(
            &group_triangles(&drawn.mesh, GolfBag::BALL_POCKET),
            centre,
            V3::new(0.0, -1.0, 0.0),
        );
        assert!(
            under.first().is_some_and(|&d| d < RADIUS + 1.0),
            "{bag_type:?}"
        );
        let rim = cup.iter().map(|p| p.y).fold(f64::MIN, f64::max);
        assert!(
            (rim - centre.y).abs() < 2.0,
            "{bag_type:?}: rim {rim}, ball {}",
            centre.y
        );
        // It is out in front of the body, which a ray back from it meets.
        let body = group_triangles(&drawn.mesh, GolfBag::BODY);
        let behind = ray_hits(&body, centre, V3::new(0.0, 0.0, -1.0));
        assert!(behind.first().is_some_and(|&d| d > RADIUS), "{bag_type:?}");
    }
    let no_pockets = bag(BagType::Stand, None, Some(0), None, None);
    assert_eq!(no_pockets.drawn().unwrap().ball, None);
}

#[test]
fn the_makers_name_is_lettered_on_a_patch_across_the_collars_front() {
    for bag_type in TYPES {
        let drawn = GolfBag::typical(bag_type).drawn().unwrap();
        let [region] = drawn.lettering[..] else {
            panic!("{bag_type:?}: {:?}", drawn.lettering);
        };
        assert_eq!(region.role, LetteringRole::Maker);
        assert_eq!(region.group, GolfBag::MAKER_LETTERING);
        let group = drawn.mesh.group(region.group).unwrap();
        let from = group.first_index as usize;
        let used: Vec<u32> = drawn.mesh.indices[from..from + group.index_count as usize].to_vec();
        let at = |i: u32| {
            let (p, uv) = (drawn.mesh.positions[i as usize], drawn.mesh.uvs[i as usize]);
            (
                V3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2])),
                uv,
            )
        };
        // Its UVs fill the region, `u` reading left to right seen from the front (`-x` to `+x`)
        // and `v` up, and the region's size is the patch's.
        let (mut least, mut most) = ((f64::MAX, 0.0f32, 0.0f32), (f64::MIN, 0.0f32, 0.0f32));
        let (mut low, mut high) = ((f64::MAX, 0.0f32), (f64::MIN, 0.0f32));
        for &i in &used {
            let (p, uv) = at(i);
            assert!((0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1]));
            if p.x < least.0 {
                least = (p.x, uv[0], uv[1]);
            }
            if p.x > most.0 {
                most = (p.x, uv[0], uv[1]);
            }
            if p.y < low.0 {
                low = (p.y, uv[1]);
            }
            if p.y > high.0 {
                high = (p.y, uv[1]);
            }
        }
        assert!(least.1 < 1e-6 && most.1 > 1.0 - 1e-6, "{bag_type:?}");
        assert!(low.1 < 1e-6 && high.1 > 1.0 - 1e-6, "{bag_type:?}");
        assert!(((high.0 - low.0) - region.height_mm).abs() < 1e-3);
        assert!(region.width_mm > 60.0 && region.width_mm > most.0 - least.0);
        // It faces the front, and every point of it stands just proud of the collar.
        let collar = group_triangles(&drawn.mesh, GolfBag::COLLAR);
        for &i in &used {
            let (p, _) = at(i);
            assert!(p.z > 0.0, "{bag_type:?}: {p:?}");
            let inward = V3::new(-p.x, 0.0, -p.z).normalized().unwrap();
            let hits = ray_hits(&collar, p, inward);
            let proud = hits.first().copied().unwrap_or(f64::MAX);
            assert!(
                proud > 0.1 && proud < 1.0,
                "{bag_type:?}: {proud} mm proud at {p:?}"
            );
        }
    }
}

#[test]
fn the_four_shapes_differ_as_their_definitions_say() {
    let extent = |bag_type: BagType| {
        let mesh = GolfBag::typical(bag_type).mesh().unwrap();
        let body = group_points(&mesh, GolfBag::COLLAR);
        let span = |f: fn(&V3) -> f64| {
            let values: Vec<f64> = body.iter().map(f).collect();
            values.iter().copied().fold(f64::MIN, f64::max)
                - values.iter().copied().fold(f64::MAX, f64::min)
        };
        let tall = group_points(&mesh, GolfBag::CUFF)
            .iter()
            .map(|p| p.y)
            .fold(f64::MIN, f64::max);
        (span(|p| p.x), span(|p| p.z), tall, mesh)
    };
    let (stand, cart, carry, tour) = (
        extent(BagType::Stand),
        extent(BagType::Cart),
        extent(BagType::Carry),
        extent(BagType::TourStaff),
    );
    // A carry bag is the narrowest, a tour bag the widest and tallest, and round.
    assert!(carry.0 < stand.0 && stand.0 < cart.0 && cart.0 < tour.0);
    assert!(tour.2 > cart.2 && cart.2 > stand.2 && stand.2 > carry.2);
    assert!((tour.0 - tour.1).abs() < 1e-3);
    // Only the stand bag has legs, and a cart bag has no strap.
    assert!(stand.3.group(GolfBag::LEGS).is_some());
    for other in [&cart.3, &carry.3, &tour.3] {
        assert!(other.group(GolfBag::LEGS).is_none());
    }
    assert!(cart.3.group(GolfBag::STRAPS).is_none());
}

#[test]
fn an_unknown_field_is_drawn_at_its_shapes_typical_figure() {
    let unknown = GolfBag::from_spec(&BagSpec::default());
    assert_eq!(unknown, GolfBag::typical(gear::TYPICAL_BAG_TYPE));
    for bag_type in TYPES {
        let typical = GolfBag::typical(bag_type);
        let spelled = bag(
            bag_type,
            Some(typical.drawn_dividers()),
            Some(typical.drawn_pockets()),
            Some(typical.drawn_straps()),
            Some(typical.has_legs()),
        );
        assert_eq!(
            typical.mesh().unwrap(),
            spelled.mesh().unwrap(),
            "{bag_type:?}"
        );
        assert_eq!(typical.has_legs(), bag_type == BagType::Stand);
    }
}

#[test]
fn the_cache_key_moves_with_every_input() {
    let base = bag(BagType::Stand, Some(14), Some(6), Some(2), Some(true));
    let key = base.content_hash().unwrap();
    assert_eq!(key, base.content_hash().unwrap());
    let moved = [
        GolfBag {
            bag_type: BagType::Cart,
            ..base
        },
        GolfBag {
            dividers: Some(5),
            ..base
        },
        GolfBag {
            dividers: None,
            ..base
        },
        GolfBag {
            pockets: Some(5),
            ..base
        },
        GolfBag {
            straps: Some(1),
            ..base
        },
        GolfBag {
            stand_legs: Some(false),
            ..base
        },
    ];
    for other in moved {
        assert_ne!(other.content_hash().unwrap(), key, "{other:?}");
    }
}

#[test]
fn a_bag_round_trips_through_a_gmesh_file_and_names_its_groups() {
    let mesh = bag(BagType::Stand, Some(14), Some(6), Some(2), Some(true))
        .mesh()
        .unwrap();
    let bytes = write_gmesh(&mesh).unwrap();
    assert_eq!(read_gmesh(&bytes).unwrap(), mesh);
    let names: Vec<(&str, &str)> = mesh
        .groups
        .iter()
        .map(|g| (g.name.as_str(), g.material.as_str()))
        .collect();
    assert_eq!(
        names,
        [
            ("base", "trim"),
            ("body", "panel"),
            ("collar", "accent"),
            ("lining", "lining"),
            ("cuff", "trim"),
            ("dividers", "trim"),
            ("ball-pocket", "accent"),
            ("pockets", "accent"),
            ("straps", "trim"),
            ("stitching", "stitch"),
            ("maker-plate", "accent"),
            ("maker-lettering", "accent"),
            ("legs", "leg"),
            ("feet", "foot"),
        ]
    );
}

#[test]
fn a_bag_that_cannot_be_drawn_is_refused() {
    let refused = |golf_bag: GolfBag| matches!(golf_bag.drawn(), Err(MeshError::Input(_)));
    assert!(refused(bag(BagType::Stand, Some(0), None, None, None)));
    assert!(refused(bag(BagType::Stand, Some(16), None, None, None)));
    assert!(refused(bag(BagType::Cart, None, Some(-1), None, None)));
    assert!(refused(bag(BagType::Carry, None, None, Some(3), None)));
    assert!(refused(bag(BagType::Carry, None, None, Some(-1), None)));
    let fourteen = GolfBag::typical(BagType::Cart);
    assert!(fourteen.mouth_slots(MOST_CLUBS).is_ok());
    assert!(matches!(
        fourteen.mouth_slots(MOST_CLUBS + 1),
        Err(MeshError::Input(_))
    ));
}
