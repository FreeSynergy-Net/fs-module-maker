//! Pattern: Strategy (table) - the axes of each kind of being: one row = one parameter of the maker.

use super::record::{
    axis_range, edit_humanoid, edit_quadruped, edit_winged, humanoid, quadruped, winged,
};
use crate::Unit;
use symbios_avatar::AvatarRecord;
use symbios_avatar::plan::{humanoid_height_range, quadruped_height_range, winged_size_range};

/// One parameter: its place in the foreign record.
pub struct Axis {
    pub key: &'static str,
    pub group: &'static str,
    pub unit: Unit,
    /// The allowed range in whole numbers.
    pub range: fn() -> (i64, i64),
    pub get: fn(&AvatarRecord) -> f32,
    pub set: fn(&mut AvatarRecord, f32),
}

/// The whole number of a value: thousandths of an axis, or millimetres of a metre length (both are a factor 1000).
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn whole(value: f32) -> i64 {
    (f64::from(value) * 1000.0).round() as i64
}

/// The value of a whole number.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_precision_loss)]
pub fn value(whole: i64) -> f32 {
    (whole as f64 / 1000.0) as f32
}

fn span((low, high): (f32, f32)) -> (i64, i64) {
    (whole(low), whole(high))
}

pub static HUMANOID: [Axis; 8] = [
    Axis {
        key: "height",
        group: "body",
        unit: Unit::Millimetre,
        range: || span(humanoid_height_range()),
        get: |r| humanoid(r).height,
        set: |r, v| edit_humanoid(r, |p| p.height = v),
    },
    Axis {
        key: "mass",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| r.composites.mass,
        set: |r, v| r.composites.mass = v,
    },
    Axis {
        key: "femininity",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| r.composites.femininity,
        set: |r, v| r.composites.femininity = v,
    },
    Axis {
        key: "shoulder.width",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| humanoid(r).shoulder_width,
        set: |r, v| edit_humanoid(r, |p| p.shoulder_width = v),
    },
    Axis {
        key: "hip.width",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| humanoid(r).hip_width,
        set: |r, v| edit_humanoid(r, |p| p.hip_width = v),
    },
    Axis {
        key: "limb.length",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| humanoid(r).limb_length,
        set: |r, v| edit_humanoid(r, |p| p.limb_length = v),
    },
    Axis {
        key: "neck.length",
        group: "head",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| humanoid(r).neck_length,
        set: |r, v| edit_humanoid(r, |p| p.neck_length = v),
    },
    Axis {
        key: "head.size",
        group: "head",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| humanoid(r).head_size,
        set: |r, v| edit_humanoid(r, |p| p.head_size = v),
    },
];

pub static QUADRUPED: [Axis; 6] = [
    Axis {
        key: "height",
        group: "body",
        unit: Unit::Millimetre,
        range: || span(quadruped_height_range()),
        get: |r| quadruped(r).height,
        set: |r, v| edit_quadruped(r, |p| p.height = v),
    },
    Axis {
        key: "mass",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| r.composites.mass,
        set: |r, v| r.composites.mass = v,
    },
    Axis {
        key: "body.length",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| quadruped(r).body_length,
        set: |r, v| edit_quadruped(r, |p| p.body_length = v),
    },
    Axis {
        key: "leg.length",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| quadruped(r).leg_length,
        set: |r, v| edit_quadruped(r, |p| p.leg_length = v),
    },
    Axis {
        key: "neck.length",
        group: "head",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| quadruped(r).neck_length,
        set: |r, v| edit_quadruped(r, |p| p.neck_length = v),
    },
    Axis {
        key: "head.size",
        group: "head",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| quadruped(r).head_size,
        set: |r, v| edit_quadruped(r, |p| p.head_size = v),
    },
];

pub static WINGED: [Axis; 3] = [
    Axis {
        key: "size",
        group: "body",
        unit: Unit::Millimetre,
        range: || span(winged_size_range()),
        get: |r| winged(r).size,
        set: |r, v| edit_winged(r, |p| p.size = v),
    },
    Axis {
        key: "mass",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| r.composites.mass,
        set: |r, v| r.composites.mass = v,
    },
    Axis {
        key: "wing.length",
        group: "body",
        unit: Unit::Thousandth,
        range: axis_range,
        get: |r| winged(r).wing_length,
        set: |r, v| edit_winged(r, |p| p.wing_length = v),
    },
];
