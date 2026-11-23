//! The shaft, the ferrule and the grip (the M45 plan's P13), measured off the mesh. The grip cap's
//! top is the spec's length up the shaft's axis from where the axis meets the ground, and the axis
//! stands at the spec's lie. The shaft is the club's length less the grip cap and the head's part,
//! the ferrule sits on the hosel, steel is stepped, the grip tapers and carries its pattern, and
//! every part is a closed, sound solid inside its share of a club's triangle budget. [M45 P13]

mod common;

use common::{assert_sound, group_alone, group_points, rings, Axis};
use contracts::club_spec::ShaftMaterial;
use gear::{
    address_frame, write_gmesh, Hosel, Mesh, MeshError, ShaftAssembly, GRIP_LENGTH_MM,
    SHAFT_ASSEMBLY_TRIANGLES, V3,
};

const fn club(
    length_in: f64,
    lie_deg: f64,
    material: Option<ShaftMaterial>,
    hosel: Hosel,
) -> ShaftAssembly {
    ShaftAssembly {
        length_in,
        lie_deg,
        material,
        hosel,
    }
}

/// A bag's spread of lengths, lies, materials and both hosels, the unknown material included.
const CLUBS: [(&str, ShaftAssembly); 6] = [
    (
        "driver",
        club(45.5, 58.0, Some(ShaftMaterial::Graphite), Hosel::WOOD),
    ),
    (
        "3 hybrid",
        club(40.5, 60.0, Some(ShaftMaterial::Graphite), Hosel::WOOD),
    ),
    (
        "7 iron",
        club(37.0, 62.5, Some(ShaftMaterial::Steel), Hosel::IRON),
    ),
    (
        "7 iron, multi-material",
        club(37.0, 62.5, Some(ShaftMaterial::MultiMaterial), Hosel::IRON),
    ),
    (
        "pitching wedge, material unknown",
        club(35.75, 64.0, None, Hosel::IRON),
    ),
    (
        "putter",
        club(34.0, 70.0, Some(ShaftMaterial::Steel), Hosel::IRON),
    ),
];

const SEVEN_IRON: ShaftAssembly = CLUBS[2].1;

/// A ring's points sit within this of each other up the axis once narrowed to `f32`, and the
/// closest two rings of any part here (the grip's cap edge) are 0.19 mm apart.
const RING_GAP_MM: f64 = 0.05;

/// The tolerance the closed checks weld positions under, as `tests/shapes.rs` has it.
const WELD_MM: f32 = 1e-3;

fn mesh(assembly: &ShaftAssembly) -> Mesh {
    assembly.mesh().unwrap()
}

/// The shaft's axis, fitted to the shaft's own points.
fn axis(mesh: &Mesh) -> Axis {
    Axis::principal(&group_points(mesh, ShaftAssembly::SHAFT))
}

#[test]
fn the_grip_caps_top_is_the_specs_length_up_the_axis_from_the_ground_line() {
    // The plan's P13 pin: from the grip cap to the sole's ground line is `length_in`, within 1 mm.
    // The ground line is `y = 0`, where P14's heads put their soles.
    for (name, assembly) in CLUBS {
        let mesh = mesh(&assembly);
        let axis = axis(&mesh);
        let cap = mesh
            .positions
            .iter()
            .map(|p| axis.along(V3::new(p[0].into(), p[1].into(), p[2].into())))
            .fold(f64::MIN, f64::max);
        let length = assembly.length_in * 25.4;
        assert!(
            (cap - length).abs() <= 1.0,
            "{name}: the cap's top is {cap} mm up the axis, for a {length} mm club"
        );
        // Not a wide tolerance in use: the drawing is exact to f32.
        assert!((cap - length).abs() < 0.01, "{name}: {cap} for {length}");
    }
}

#[test]
fn the_shaft_stands_at_the_specs_lie_leaning_toward_plus_x_with_the_face_along_plus_z() {
    for (name, assembly) in CLUBS {
        let axis = axis(&mesh(&assembly));
        assert!(
            (axis.elevation_deg() - assembly.lie_deg).abs() < 0.1,
            "{name}: the axis stands {}° above the ground, for a {}° lie",
            axis.elevation_deg(),
            assembly.lie_deg
        );
        // In the plane z = 0, leaning toward the golfer's side, so a head's face looks along +z.
        assert!(
            axis.direction.z.abs() < 1e-6,
            "{name}: {:?}",
            axis.direction
        );
        assert!(axis.direction.x > 0.0, "{name}: {:?}", axis.direction);
        assert!(axis.ground_point().length() < 0.01, "{name}");
    }
}

#[test]
fn address_frame_leans_the_shafts_axis_to_the_lie_and_keeps_z() {
    let frame = address_frame(60.0).unwrap();
    let up = frame.direction(V3::Y);
    let (s, c) = 60.0_f64.to_radians().sin_cos();
    assert!((up - V3::new(c, s, 0.0)).length() < 1e-12, "{up:?}");
    assert!((frame.direction(V3::Z) - V3::Z).length() < 1e-12);
    assert!(frame.point(V3::ZERO).length() < 1e-12);
    assert!(address_frame(f64::NAN).is_none());
}

#[test]
fn the_shaft_is_the_clubs_length_less_the_grip_cap_and_the_heads_part() {
    for (name, assembly) in CLUBS {
        let mesh = mesh(&assembly);
        let axis = axis(&mesh);
        let shaft = rings(
            &group_points(&mesh, ShaftAssembly::SHAFT),
            &axis,
            RING_GAP_MM,
        );
        let (tip, butt) = (shaft[0].along, shaft[shaft.len() - 1].along);
        let h = assembly.hosel;
        assert!(
            (tip - (h.top_mm - h.bore_mm)).abs() < 0.01,
            "{name}: the tip is {tip} mm up, inside the hosel's bore"
        );
        // Under the cap: an eighth of an inch short of the club's length.
        let length = assembly.length_in * 25.4;
        assert!(
            (length - butt - 25.4 / 8.0).abs() < 0.01,
            "{name}: the butt is {butt} mm up a {length} mm club"
        );
        assert!(
            (butt - tip - assembly.shaft_length_mm()).abs() < 0.01,
            "{name}: {} mm of shaft, for {}",
            butt - tip,
            assembly.shaft_length_mm()
        );
    }
}

#[test]
fn the_ferrule_sits_on_the_hosels_top_and_stands_proud_of_the_shaft() {
    for (name, assembly) in CLUBS {
        let mesh = mesh(&assembly);
        let axis = axis(&mesh);
        let ferrule = rings(
            &group_points(&mesh, ShaftAssembly::FERRULE),
            &axis,
            RING_GAP_MM,
        );
        let h = assembly.hosel;
        let (foot, top) = (ferrule[0], ferrule[ferrule.len() - 1]);
        assert!(
            (foot.along - h.top_mm).abs() < 0.01,
            "{name}: the ferrule's foot is {} mm up, on a hosel {} mm up",
            foot.along,
            h.top_mm
        );
        assert!((top.along - (h.top_mm + h.ferrule_mm)).abs() < 0.01);
        assert!(
            (foot.most - h.outer_diameter_mm / 2.0).abs() < 1e-3,
            "{name}: the foot matches the hosel"
        );
        // Its lip covers the shaft where it ends, so no cut end of shaft shows.
        let shaft_there = rings(
            &group_points(&mesh, ShaftAssembly::SHAFT),
            &axis,
            RING_GAP_MM,
        )
        .iter()
        .filter(|r| r.along <= top.along + 1.0)
        .map(|r| r.most)
        .fold(0.0, f64::max);
        assert!(
            top.most > shaft_there + 0.2,
            "{name}: a {} mm lip over a {shaft_there} mm shaft",
            top.most
        );
    }
}

#[test]
fn a_hosel_with_no_ferrule_draws_none() {
    let bare = ShaftAssembly {
        hosel: Hosel {
            ferrule_mm: 0.0,
            ..Hosel::IRON
        },
        ..SEVEN_IRON
    };
    let mesh = mesh(&bare);
    let names: Vec<&str> = mesh.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, [ShaftAssembly::SHAFT, ShaftAssembly::GRIP]);
}

/// The shaft's profile off the mesh, tip to butt, without the poles that close its ends.
fn shaft_profile(assembly: &ShaftAssembly) -> Vec<(f64, f64)> {
    let mesh = mesh(assembly);
    let axis = axis(&mesh);
    rings(
        &group_points(&mesh, ShaftAssembly::SHAFT),
        &axis,
        RING_GAP_MM,
    )
    .iter()
    .map(|r| (r.along, r.most))
    .collect()
}

#[test]
fn steel_is_stepped_and_graphite_multi_material_and_an_unknown_shaft_are_smooth_tapers() {
    for (name, assembly) in CLUBS {
        let profile = shaft_profile(&assembly);
        // A step: the radius rising by more than 0.1 mm within 5 mm up the axis.
        let steps = profile
            .windows(2)
            .filter(|w| w[1].1 - w[0].1 > 0.1 && w[1].0 - w[0].0 < 5.0)
            .count();
        let expected = if assembly.material == Some(ShaftMaterial::Steel) {
            9
        } else {
            0
        };
        assert_eq!(steps, expected, "{name}: {profile:?}");
        // Every shaft tapers: never narrower toward the butt, from the bore's diameter to 0.600 in.
        for w in profile.windows(2) {
            assert!(w[1].1 >= w[0].1 - 1e-4, "{name}: {w:?}");
        }
        assert!((profile[0].1 - assembly.hosel.bore_diameter_mm / 2.0).abs() < 1e-3);
        assert!((profile[profile.len() - 1].1 - 0.3 * 25.4).abs() < 1e-3);
    }
}

#[test]
fn the_shaft_never_shows_through_the_grip() {
    for (name, assembly) in CLUBS {
        let mesh = mesh(&assembly);
        let axis = axis(&mesh);
        let length = assembly.length_in * 25.4;
        let mouth = length - GRIP_LENGTH_MM;
        // The grip's side, clear of its two ends, which close onto the axis.
        let grip_least = group_points(&mesh, ShaftAssembly::GRIP)
            .into_iter()
            .filter(|&p| axis.along(p) > mouth + 0.5 && axis.along(p) < length - 3.0)
            .map(|p| axis.across(p))
            .fold(f64::MAX, f64::min);
        let shaft_most = group_points(&mesh, ShaftAssembly::SHAFT)
            .into_iter()
            .filter(|&p| axis.along(p) > mouth)
            .map(|p| axis.across(p))
            .fold(0.0, f64::max);
        assert!(
            grip_least > shaft_most + 0.5,
            "{name}: a {shaft_most} mm shaft under a grip as thin as {grip_least} mm"
        );
    }
}

#[test]
fn the_grip_tapers_from_its_cap_to_its_mouth_and_its_crosshatch_is_shallow() {
    let mesh = mesh(&SEVEN_IRON);
    let axis = axis(&mesh);
    let length = SEVEN_IRON.length_in * 25.4;
    let grip = rings(
        &group_points(&mesh, ShaftAssembly::GRIP),
        &axis,
        RING_GAP_MM,
    );
    // The side's rings: clear of the mouth's ring (which the bottom pole joins) and of the cap's
    // rounded edge.
    let side: Vec<_> = grip
        .iter()
        .filter(|r| r.least > 1.0 && r.along < length - 2.5 + 1e-3)
        .collect();
    assert!(side.len() > 60, "{} side rings", side.len());
    // Up from the mouth: never narrower toward the cap. A ring's `most` is its land, at most a
    // sixteenth of the groove depth below the untouched radius, which the taper outgrows from
    // one ring to the next.
    for w in side.windows(2) {
        assert!(
            w[1].most >= w[0].most - 1e-3,
            "the grip narrows toward its cap: {w:?}"
        );
    }
    let (mouth, cap) = (side[0], side[side.len() - 1]);
    assert!(
        cap.most - mouth.most > 2.5,
        "a {} mm cap end and a {} mm mouth",
        cap.most,
        mouth.most
    );
    // Cut into most of the side, never deeper than half a millimetre, and round at both ends.
    let cut = |r: &&common::Ring| r.most - r.least;
    let deepest = side.iter().map(cut).fold(0.0, f64::max);
    assert!(
        deepest > 0.3 && deepest < 0.5,
        "the deepest cut is {deepest}"
    );
    let patterned = side.iter().filter(|r| cut(r) > 0.2).count();
    assert!(
        patterned * 3 > side.len() * 2,
        "{patterned} of {}",
        side.len()
    );
    for end in [side[0], side[1], side[side.len() - 1], side[side.len() - 2]] {
        assert!(cut(&end) < 1e-3, "{end:?} is not round");
    }
}

#[test]
fn every_part_is_a_closed_sound_solid() {
    for (name, assembly) in CLUBS {
        let mesh = mesh(&assembly);
        assert_sound(&mesh);
        for group in &mesh.groups {
            let part = group_alone(&mesh, &group.name);
            assert!(
                part.is_closed(WELD_MM),
                "{name}: the {} is open",
                group.name
            );
            assert!(
                part.volume() > 0.0,
                "{name}: the {} is inside out",
                group.name
            );
        }
        // It writes as a file, which holds it to the same rules on the way out.
        write_gmesh(&mesh).unwrap();
    }
}

#[test]
fn the_groups_are_named_and_the_shaft_is_drawn_in_its_material() {
    let names = |assembly: &ShaftAssembly| {
        mesh(assembly)
            .groups
            .iter()
            .map(|g| (g.name.clone(), g.material.clone()))
            .collect::<Vec<_>>()
    };
    let expected = |shaft: &str| {
        vec![
            ("shaft".to_owned(), shaft.to_owned()),
            ("ferrule".to_owned(), "ferrule".to_owned()),
            ("grip".to_owned(), "grip".to_owned()),
        ]
    };
    assert_eq!(names(&CLUBS[0].1), expected("graphite"));
    assert_eq!(names(&CLUBS[2].1), expected("steel"));
    assert_eq!(names(&CLUBS[3].1), expected("multi_material"));
    // Unknown: a neutral material, which claims neither steel nor graphite.
    assert_eq!(names(&CLUBS[4].1), expected("shaft"));
}

#[test]
fn the_assembly_stays_inside_its_share_of_a_clubs_triangle_budget() {
    for (name, assembly) in CLUBS {
        let count = mesh(&assembly).triangle_count();
        assert!(
            count <= SHAFT_ASSEMBLY_TRIANGLES,
            "{name}: {count} triangles"
        );
    }
}

// A fifth of C19's 40,000 for a club, which leaves a head at least 32,000.
const _: () = assert!(40_000 - SHAFT_ASSEMBLY_TRIANGLES >= 32_000);

#[test]
fn the_cache_key_moves_with_every_input() {
    let key = |a: &ShaftAssembly| a.content_hash().unwrap();
    let base = key(&SEVEN_IRON);
    let again = SEVEN_IRON;
    assert_eq!(base, key(&again));
    let changed = [
        ShaftAssembly {
            length_in: 37.25,
            ..SEVEN_IRON
        },
        ShaftAssembly {
            lie_deg: 63.0,
            ..SEVEN_IRON
        },
        ShaftAssembly {
            material: Some(ShaftMaterial::Graphite),
            ..SEVEN_IRON
        },
        ShaftAssembly {
            material: None,
            ..SEVEN_IRON
        },
        ShaftAssembly {
            hosel: Hosel::WOOD,
            ..SEVEN_IRON
        },
        ShaftAssembly {
            hosel: Hosel {
                ferrule_mm: 25.4,
                ..Hosel::IRON
            },
            ..SEVEN_IRON
        },
    ];
    for (i, other) in changed.iter().enumerate() {
        assert_ne!(key(other), base, "change {i} kept the key");
        for later in &changed[i + 1..] {
            assert_ne!(key(other), key(later));
        }
    }
}

#[test]
fn a_club_that_cannot_be_assembled_is_refused() {
    let refused = |assembly: ShaftAssembly, why: &str| match assembly.mesh() {
        Err(MeshError::Input(message)) => {
            assert!(message.contains(why), "{message:?} does not say {why:?}")
        }
        other => panic!("{why}: {other:?}"),
    };
    for lie in [0.0, 90.0, -5.0] {
        refused(
            ShaftAssembly {
                lie_deg: lie,
                ..SEVEN_IRON
            },
            "a lie of",
        );
    }
    refused(
        ShaftAssembly {
            length_in: f64::NAN,
            ..SEVEN_IRON
        },
        "not finite",
    );
    refused(
        ShaftAssembly {
            length_in: 14.0,
            ..SEVEN_IRON
        },
        "of shaft between its ferrule and its grip",
    );
    refused(
        ShaftAssembly {
            hosel: Hosel {
                bore_mm: 70.0,
                ..Hosel::IRON
            },
            ..SEVEN_IRON
        },
        "must sit inside the hosel",
    );
    refused(
        ShaftAssembly {
            hosel: Hosel {
                outer_diameter_mm: 10.0,
                ..Hosel::IRON
            },
            ..SEVEN_IRON
        },
        "cannot take a ferrule",
    );
    refused(
        ShaftAssembly {
            hosel: Hosel {
                ferrule_mm: 1.0,
                ..Hosel::IRON
            },
            ..SEVEN_IRON
        },
        "a ferrule 1 mm long",
    );
    refused(
        ShaftAssembly {
            hosel: Hosel {
                bore_diameter_mm: 15.0,
                ..Hosel::IRON
            },
            ..SEVEN_IRON
        },
        "a shaft tapers out from its tip",
    );
}
