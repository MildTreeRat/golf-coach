//! Where the club met the ground, once for every method that can say. [M44 P2]
//!
//! **One question, many methods, and each method declares what it sees** (ADR-038 clause 1, the M44
//! plan's C1), as [`crate::face_impact`] does for where on the face. M44's foot-powder line on grass
//! (`impact::powder`, from P18) sees a divot's start and end, and its low point only as an estimate
//! from them: the divot's middle (ADR-038 clause 6, the plan's C9). It never sees an angle of attack,
//! because a divot shows where the club was in the ground and not the path it came in on, and an
//! angle inferred from one would be a guessed score (ADR-010 §2). [`LowPointMethod::sees`] says what a
//! method sees, and [`GroundContact`]'s [`Validate`] refuses a value on a quantity its method cannot
//! see, so a reading that claims more than its method saw is refused at the boundary rather than
//! believed.
//!
//! **Three sights, not two.** [`crate::face_impact::ImpactAxes`] is a pair of `bool`s, because a face
//! axis is either seen or not. Powder's low point is neither: it is held, and it is derived rather than
//! read, so a view that shows it must say "estimated" (the plan's rule 6). [`Sight::Estimated`] is that
//! third answer, and it lives on the method rather than on the value, so no reading can promote its own
//! estimate to a measurement.
//!
//! **No Python twin, and none is coming**, as with [`crate::face_impact`]: the question was asked after
//! the pivot (ADR-034) and frozen Python never gains it (ADR-035 clause 4).
//!
//! # What does not change
//!
//! [`ShotData`](crate::shot::ShotData) keeps its `low_point` and `attack_angle`, and the units here
//! are theirs where it has them: `low_point` in **inches, + ahead of the ball**, and `attack_angle` in
//! **degrees, + up**. A divot's start and end are inches from the powder line, **+ after it**, toward
//! the target, which is ahead of the ball because the ball sits on the line (ADR-038 clause 3). Nothing
//! converts a [`GroundContact`] into a shot in M44 (the plan's rule 5, ADR-038 clause 12): a drill's
//! strikes are untracked (ADR-034 §3), and what a later milestone needs before a divot may feed
//! `ShotData.low_point` is ADR-038's Consequences.
//!
//! # A method later is a new variant
//!
//! [`LowPointMethod::sees`] is a `match` with one arm per variant and no wildcard.
//! [`LowPointMethod::Towel`] is the second (M54): a towel behind the ball estimates the low point and
//! sees neither a divot nor an angle of attack, and the match did not compile until it said so. A
//! later method (a launch monitor's printed `low_point` and `attack_angle`, the day a real device in
//! `devices.json` prints them) is the same. So is the version rule in [`GroundContact`]'s
//! [`Validate`], so a method does not compile until it says which ledger its `method_version` is on.

use serde::{Deserialize, Serialize};

use crate::{ge, ContractError, Validate};

/// The powder reader's version: which generation of `impact::powder::read_powder` made a reading.
/// [M44 P2]
///
/// Every stored powder strike carries it (the M44 plan's C3, `reader_version`), as a tape strike
/// carries [`TAPE_READER_VERSION`](crate::face_impact::TAPE_READER_VERSION). **Bump it whenever a
/// re-read of the same photo could produce a different reading**: a moved start or end, a different
/// outcome (read, pick or not read), a new refusal, a changed strip or a changed scale. Then a stored
/// strike can say whether re-reading its crop would change it, which is what makes re-reading the kept
/// crops later possible (the plan's *Not in M44*). The rule is the plan's rule 4: a phase that changes
/// what the reader produces **after P22** (the reader's gate) bumps it in the same change. Before P22
/// the reader is being built, and it reads no stored strike before P24 wires it into the facade, so
/// nothing it stamps can go stale.
///
/// A ledger of its own, beside [`crate::swing::ANALYSIS_VERSION`],
/// [`SCREEN_PARSER_VERSION`](crate::shot::SCREEN_PARSER_VERSION),
/// [`CAREER_VERSION`](crate::career::CAREER_VERSION) and
/// [`TAPE_READER_VERSION`](crate::face_impact::TAPE_READER_VERSION), because it ages a different
/// record: a powder strike's divot, which none of the other four reads and which moves none of them.
///
/// 0 is not an entry, as it is not one on the tape's ledger: the ledger starts at the first reader,
/// so a strike can never name a reader that did not exist.
///
/// 1 (M44): the foot-powder reader as P22 gated it, checked by eye on P16's photos at P23
///   (ADR-038 clause 11), with no inch error measured against a truth. It read each photo against
///   the line's last strip of 24 in, centred on that photo's newest divot.
/// 2 (M44 P23b): the line's last strip is its photo's whole search strip, as long as the line ran
///   in the photo, so a divot the last photo showed is never one the reference did not see (the
///   plan's P22 finding 3, the user's option (a) at P23). The 24 in strip stays the crop. No strike
///   was stored at 1: the facade did not read through the reader before P24.
/// 3 (M44 P28b): the registration lines the two strips' turf up with the soil left out of both, as
///   the line's band already was, and a photo that sees none of the last strip's divots registers on
///   the turf alone. Two new divots photographed three balls on from the last strip are read, where
///   at 2 they lay over the two old ones and the photo was `no_new_divot` (the plan's P24 finding 4,
///   the user's option (a)). On even grass, with nothing but soil to line up on, a photo registers
///   neither way and is a new line's. Strikes at 2 were stored only on the Simulator (P28's drawn
///   drill): no phone read one.
pub const POWDER_READER_VERSION: i64 = 3;

/// The towel reader's version: which generation of the towel reader made a reading. [M54 P2]
///
/// Every stored towel strike carries it (ADR-038's M54 addendum, D20), as a powder strike carries
/// [`POWDER_READER_VERSION`]. **Bump it whenever a re-read of the same clip could produce a different
/// reading**, in the same change, on the terms the powder ledger already states.
///
/// 0 (M54 P2): no reader has answered. Unlike powder, 0 is a legal stamp: the key is published
/// before the reader, so a contact may carry it. A negative names nothing. The validation floor
/// stays 0 when this constant moves, so a contact stamped before the reader still names this ledger.
///
/// 1 (M54 P20): the towel reader as P20 gated it on drawn frames (`impact::towel::read_towel`).
/// A club that meets the towel before the ball is contacted, with inches behind the ball when the
/// ball's width can scale them. A club that reaches the ball with the towel untouched is cleared,
/// inches blank. No ball, or no towel, is unclear and carries no flag and no inches.
///
/// 2 (M54 P22): the same reader on the real clips. A cream ball and a brown or grey towel on a
/// bright mat are found, and a clip the drawn detectors cannot judge is contacted when the towel
/// lifts or cleared when the ball leaves with the towel still. Drawn frames still answer as 1 did.
pub const TOWEL_READER_VERSION: i64 = 2;

/// How a reading of where the club met the ground was made.
///
/// The wire spelling is `snake_case`, [`crate::face_impact::ImpactMethod`]'s (the plan's P1 finding
/// 5), so `FootPowder` is `"foot_powder"`, the spelling `contracts::drill`'s powder drill method takes
/// for its directory (the plan's C2 and C13). `Towel` is `"towel"`, the towel method's directory
/// segment (the M54 plan's C1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LowPointMethod {
    /// A straight line of foot powder sprayed across the target line on grass, the next ball set on
    /// it before each swing and photographed from address: `impact::powder` (M44). The newest divot is
    /// found against the line's previous photo, and the ball in frame is the scale (ADR-038 clauses 3
    /// and 6).
    FootPowder,
    /// A towel a few inches behind the ball on the mat, filmed from the toe side, a few inches above
    /// the mat, looking across the target line (ADR-038's M54 addendum). The reader estimates where
    /// the club met the ground, in `ShotData.low_point`'s inches, and sees no divot and no angle of
    /// attack. [`TOWEL_READER_VERSION`] is the reader that answers.
    Towel,
}

impl LowPointMethod {
    /// What this method sees. A new variant fails to compile here until it says (the module doc).
    pub fn sees(self) -> LowPointSight {
        match self {
            LowPointMethod::FootPowder => LowPointSight {
                divot_start: Sight::Measured,
                divot_end: Sight::Measured,
                low_point: Sight::Estimated,
                attack_angle: Sight::Unseen,
            },
            LowPointMethod::Towel => LowPointSight {
                divot_start: Sight::Unseen,
                divot_end: Sight::Unseen,
                low_point: Sight::Estimated,
                attack_angle: Sight::Unseen,
            },
        }
    }

    /// The wire name, for a refusal's message: one spelling with the serialized form.
    fn as_str(self) -> &'static str {
        match self {
            LowPointMethod::FootPowder => "foot_powder",
            LowPointMethod::Towel => "towel",
        }
    }
}

/// How a method knows one quantity, if it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sight {
    /// Read off what the method looks at: powder's divot start and end, from the photo.
    Measured,
    /// Held, but derived rather than read, and every view that shows it says "estimated" (the plan's
    /// rule 6): powder's low point, the divot's middle.
    Estimated,
    /// Not seen at all, so a reading by this method holds no value there, not even 0.
    Unseen,
}

impl Sight {
    /// Whether a reading by a method with this sight may hold a value. Measured and estimated both
    /// may: the difference is what a view says beside the number, not whether there is one.
    fn holds_a_value(self) -> bool {
        match self {
            Sight::Measured | Sight::Estimated => true,
            Sight::Unseen => false,
        }
    }
}

/// What one method sees of the four quantities a [`GroundContact`] can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LowPointSight {
    /// Where the divot starts: [`GroundContact::divot_start_in`].
    pub divot_start: Sight,
    /// Where the divot ends: [`GroundContact::divot_end_in`].
    pub divot_end: Sight,
    /// The low point: [`GroundContact::low_point_in`], `ShotData.low_point`.
    pub low_point: Sight,
    /// The angle of attack: [`GroundContact::attack_angle_deg`], `ShotData.attack_angle`.
    pub attack_angle: Sight,
}

/// One reading of where the club met the ground, by one method.
///
/// **A quantity the method did not read is `None`, never 0** (ADR-010 §2): 0 is on the line, a claim.
/// On the wire an absent value is an absent key, as in [`crate::face_impact`], and a `null` that
/// arrives still reads as absent.
///
/// **What this does not check** is how the quantities relate: whether a start comes with an end, or
/// whether an estimated low point is the middle of the divot it was estimated from. Those are rules of
/// one method, and they live with it: the powder strike's (`contracts::powder`, P6) and the estimate's
/// derivation (`analysis::powder`, P8, the plan's C9). This shape holds each method to what it sees.
/// Towel's estimate is the one presence rule that lives here rather than on a strike: it is the only
/// quantity that method holds, so omitting the inches is refused in [`Validate`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct GroundContact {
    /// Where the divot starts, inches from the line, + after it toward the target. A start before the
    /// line is negative, which is a fat strike.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divot_start_in: Option<f64>,
    /// Where the divot ends, inches from the line, + after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divot_end_in: Option<f64>,
    /// The low point, inches, + ahead of the ball: `ShotData.low_point`'s units. For
    /// [`LowPointMethod::FootPowder`] an estimate ([`Sight::Estimated`]), the divot's middle, which
    /// a reading may still omit while the divot carries the measurement. For
    /// [`LowPointMethod::Towel`] the same sight, and the only quantity the method holds, so omitting
    /// it is refused: an estimate with no number is not an estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low_point_in: Option<f64>,
    /// The angle of attack, degrees, + up (hitting up on the ball): `ShotData.attack_angle`'s units.
    /// Refused on a method whose [`LowPointSight::attack_angle`] is [`Sight::Unseen`], which foot
    /// powder's is, and towel's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_angle_deg: Option<f64>,
    pub method: LowPointMethod,
    /// The version of the reader that made this: [`POWDER_READER_VERSION`] for
    /// [`LowPointMethod::FootPowder`], [`TOWEL_READER_VERSION`] for [`LowPointMethod::Towel`].
    ///
    /// Checked against its method, unlike [`crate::face_impact::FaceImpact::method_version`]: there
    /// the replay has no version key to check against, and here every method has one (`Validate`'s
    /// `match`).
    pub method_version: i64,
}

crate::validated!(GroundContact);

impl Validate for GroundContact {
    fn validate(&self) -> Result<(), ContractError> {
        let sight = self.method.sees();
        let method = self.method;
        quantity(
            "GroundContact.divot_start_in",
            self.divot_start_in,
            sight.divot_start,
            method,
            ("the divot's start", "inches"),
        )?;
        quantity(
            "GroundContact.divot_end_in",
            self.divot_end_in,
            sight.divot_end,
            method,
            ("the divot's end", "inches"),
        )?;
        quantity(
            "GroundContact.low_point_in",
            self.low_point_in,
            sight.low_point,
            method,
            ("the low point", "inches"),
        )?;
        quantity(
            "GroundContact.attack_angle_deg",
            self.attack_angle_deg,
            sight.attack_angle,
            method,
            ("the angle of attack", "degrees"),
        )?;
        // A `match`, so a method added says which ledger its version is on (the module doc). The
        // powder ledger starts at 1, so 0 would name a reader that never existed. Towel's key is
        // published at 0 before any reader, so 0 is a legal stamp there and a negative is not.
        match method {
            LowPointMethod::FootPowder => {
                ge("GroundContact.method_version", self.method_version, 1)
            }
            LowPointMethod::Towel => {
                // Powder may omit its estimate: the divot is the measurement, and the middle is
                // derived later. A towel contact's only quantity is that estimate, so an absent
                // number is not a reading (ADR-038's M54 addendum). The check follows the sight,
                // so it is the estimated answer that requires the inches.
                if sight.low_point == Sight::Estimated && self.low_point_in.is_none() {
                    return Err(ContractError {
                        field: "GroundContact.low_point_in".to_string(),
                        problem: format!(
                            "{} estimates the low point, so the inches are required",
                            method.as_str()
                        ),
                    });
                }
                ge("GroundContact.method_version", self.method_version, 0)
            }
        }
    }
}

/// One quantity's value: absent, or held by a method that sees it and a finite number.
///
/// Finiteness is checked here rather than through a bound, for [`crate::face_impact`]'s reason: no
/// bound applies, since every quantity is signed (a fat strike starts before the line, a descending
/// blow has a negative angle), and a NaN or an infinity is not a place on the ground. `serde_json`
/// cannot carry either, so one reaching this check was assembled in code.
fn quantity(
    field: &str,
    value: Option<f64>,
    sight: Sight,
    method: LowPointMethod,
    (name, unit): (&str, &str),
) -> Result<(), ContractError> {
    let Some(value) = value else {
        return Ok(());
    };
    if !sight.holds_a_value() {
        return Err(ContractError {
            field: field.to_string(),
            problem: format!(
                "{} cannot see {name}, so it holds no value there (got {value})",
                method.as_str()
            ),
        });
    }
    if !value.is_finite() {
        return Err(ContractError {
            field: field.to_string(),
            problem: format!("{value} is not a finite number of {unit}"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A refusal names the method by its wire name, so the two spellings must be one.
    #[test]
    fn a_refusal_spells_the_method_as_the_wire_does() {
        // The refusal message spells the method by `as_str`, so that spelling is the wire's.
        for method in [LowPointMethod::FootPowder, LowPointMethod::Towel] {
            assert_eq!(
                serde_json::to_value(method).unwrap(),
                serde_json::Value::from(method.as_str())
            );
        }
    }

    #[test]
    fn only_an_unseen_quantity_holds_no_value() {
        assert!(Sight::Measured.holds_a_value());
        assert!(Sight::Estimated.holds_a_value());
        assert!(!Sight::Unseen.holds_a_value());
    }
}
