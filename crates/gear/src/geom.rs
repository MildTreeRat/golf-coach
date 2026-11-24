//! The vector arithmetic every shape shares, in `f64`. [M45 P12]
//!
//! Shapes are computed in `f64` and narrowed to `f32` only when a surface joins a
//! [`Mesh`](crate::Mesh). A club is about 1,100 mm long, where one `f32` step is about 0.0001 mm,
//! so storing in `f32` costs nothing the later pins can see (P13's 1 mm, P14's 0.2 mm and 0.1°),
//! while chaining sweep frames and arc lengths in `f32` would put the error where they look.

use std::ops::{Add, Mul, Neg, Sub};

/// A point or a direction in the mesh's frame, in millimetres (the crate doc's *Coordinates*).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl V3 {
    pub const ZERO: V3 = V3::new(0.0, 0.0, 0.0);
    pub const X: V3 = V3::new(1.0, 0.0, 0.0);
    pub const Y: V3 = V3::new(0.0, 1.0, 0.0);
    pub const Z: V3 = V3::new(0.0, 0.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64) -> V3 {
        V3 { x, y, z }
    }

    pub fn dot(self, other: V3) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: V3) -> V3 {
        V3::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    /// This direction at unit length, or `None` for a zero or non-finite one, which has none.
    pub fn normalized(self) -> Option<V3> {
        let length = self.length();
        (length.is_finite() && length > 0.0)
            .then(|| V3::new(self.x / length, self.y / length, self.z / length))
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, other: V3) -> V3 {
        V3::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, other: V3) -> V3 {
        V3::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, by: f64) -> V3 {
        V3::new(self.x * by, self.y * by, self.z * by)
    }
}

impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        V3::new(-self.x, -self.y, -self.z)
    }
}

/// A point in a section's or a profile's own plane, in millimetres: `x` across and `y` up, and for
/// a [`lathe`](crate::lathe)'s profile the radius and the height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct P2 {
    pub x: f64,
    pub y: f64,
}

impl P2 {
    pub const fn new(x: f64, y: f64) -> P2 {
        P2 { x, y }
    }

    /// The point in 3D, in its plane `z = 0`, which is where a [`Transform`] places a section from.
    pub const fn lifted(self) -> V3 {
        V3::new(self.x, self.y, 0.0)
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    pub fn dot(self, other: P2) -> f64 {
        self.x * other.x + self.y * other.y
    }
}

/// Points in a section's plane are added and scaled as [`V3`]s are, because an iron's sections
/// (P14) are worked out in their own plane, from the face's directions in it, before a
/// [`Transform`] places them.
impl Add for P2 {
    type Output = P2;
    fn add(self, other: P2) -> P2 {
        P2::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for P2 {
    type Output = P2;
    fn sub(self, other: P2) -> P2 {
        P2::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f64> for P2 {
    type Output = P2;
    fn mul(self, by: f64) -> P2 {
        P2::new(self.x * by, self.y * by)
    }
}

/// A rigid placement: a rotation, then a translation.
///
/// **No scale**, so a normal moves as any direction does and stays unit length. A shape that needs
/// a size builds its points at that size (a sweep scales its section before placing it), which is
/// cheaper to reason about than an inverse transpose for the normals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// The rotation's rows.
    rows: [[f64; 3]; 3],
    translation: V3,
}

/// How far from orthonormal a [`Transform::frame`]'s axes may be. Sweep frames are re-made
/// orthonormal at every point, so they sit near 1e-16; this only refuses a caller's mistake.
const FRAME_TOLERANCE: f64 = 1e-9;

impl Transform {
    pub const IDENTITY: Transform = Transform {
        rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: V3::ZERO,
    };

    pub const fn translation(by: V3) -> Transform {
        Transform {
            rows: Transform::IDENTITY.rows,
            translation: by,
        }
    }

    /// A turn of `radians` about `axis` through the origin, right-handed: counter-clockwise seen
    /// from the axis's tip looking back at the origin. `None` for a zero or non-finite axis, or a
    /// non-finite angle.
    pub fn rotation(axis: V3, radians: f64) -> Option<Transform> {
        let k = axis.normalized()?;
        if !radians.is_finite() {
            return None;
        }
        let (s, c) = radians.sin_cos();
        let t = 1.0 - c;
        let rows = [
            [
                c + k.x * k.x * t,
                k.x * k.y * t - k.z * s,
                k.x * k.z * t + k.y * s,
            ],
            [
                k.y * k.x * t + k.z * s,
                c + k.y * k.y * t,
                k.y * k.z * t - k.x * s,
            ],
            [
                k.z * k.x * t - k.y * s,
                k.z * k.y * t + k.x * s,
                c + k.z * k.z * t,
            ],
        ];
        Some(Transform {
            rows,
            translation: V3::ZERO,
        })
    }

    /// The placement whose local `x`, `y` and `z` are these axes, with its local origin at
    /// `origin`. `None` unless the axes are unit length, at right angles and right-handed
    /// (`x × y = z`), each within 1e-9, and `origin` is finite.
    pub fn frame(x: V3, y: V3, z: V3, origin: V3) -> Option<Transform> {
        let unit = |v: V3| (v.length() - 1.0).abs() <= FRAME_TOLERANCE;
        let square = |a: V3, b: V3| a.dot(b).abs() <= FRAME_TOLERANCE;
        let right_handed = (x.cross(y) - z).length() <= FRAME_TOLERANCE;
        let ok = [x, y, z, origin].iter().all(|v| v.is_finite())
            && unit(x)
            && unit(y)
            && unit(z)
            && square(x, y)
            && square(y, z)
            && square(z, x)
            && right_handed;
        ok.then_some(Transform {
            rows: [[x.x, y.x, z.x], [x.y, y.y, z.y], [x.z, y.z, z.z]],
            translation: origin,
        })
    }

    /// `self`, then `next`.
    pub fn then(self, next: Transform) -> Transform {
        let mut rows = [[0.0; 3]; 3];
        for (i, row) in rows.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| next.rows[i][k] * self.rows[k][j]).sum();
            }
        }
        Transform {
            rows,
            translation: next.direction(self.translation) + next.translation,
        }
    }

    pub fn point(&self, p: V3) -> V3 {
        self.direction(p) + self.translation
    }

    pub fn direction(&self, d: V3) -> V3 {
        let row = |r: [f64; 3]| r[0] * d.x + r[1] * d.y + r[2] * d.z;
        V3::new(row(self.rows[0]), row(self.rows[1]), row(self.rows[2]))
    }

    /// The placement as a 4×4 matrix, **row by row**: the rotation's rows with the translation as
    /// the fourth column, and `[0, 0, 0, 1]` under them, so `matrix · (x, y, z, 1)` is
    /// [`Transform::point`]. In the crate's millimetres. [M45 P20, for the scene's nodes and the
    /// face frames to cross the bridge]
    ///
    /// Swift's `simd_float4x4` is built from **columns**, so it takes this matrix's transpose, and
    /// its translation then lands in the fourth column as RealityKit reads it.
    pub fn matrix(&self) -> [[f64; 4]; 4] {
        let [r0, r1, r2] = self.rows;
        let t = self.translation;
        [
            [r0[0], r0[1], r0[2], t.x],
            [r1[0], r1[1], r1[2], t.y],
            [r2[0], r2[1], r2[2], t.z],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }
}
