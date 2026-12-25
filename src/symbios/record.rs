//! Pattern: Facade - how the table of axes reads and edits the foreign record: one reader and one editor per kind of being, and the
//! range of an axis that has none of its own.

use symbios_avatar::AvatarRecord;
use symbios_avatar::plan::{Archetype, HumanoidParams, QuadrupedParams, WingedParams};

pub(super) fn axis_range() -> (i64, i64) {
    (-1000, 1000)
}

pub(super) fn humanoid(record: &AvatarRecord) -> HumanoidParams {
    match &record.archetype {
        Archetype::Humanoid(p) => *p,
        _ => HumanoidParams::default(),
    }
}

pub(super) fn quadruped(record: &AvatarRecord) -> QuadrupedParams {
    match &record.archetype {
        Archetype::Quadruped(p) => *p,
        _ => QuadrupedParams::default(),
    }
}

pub(super) fn winged(record: &AvatarRecord) -> WingedParams {
    match &record.archetype {
        Archetype::Winged(p) => *p,
        _ => WingedParams::default(),
    }
}

pub(super) fn edit_humanoid(record: &mut AvatarRecord, change: impl FnOnce(&mut HumanoidParams)) {
    if let Archetype::Humanoid(p) = &mut record.archetype {
        change(p);
    }
}

pub(super) fn edit_quadruped(record: &mut AvatarRecord, change: impl FnOnce(&mut QuadrupedParams)) {
    if let Archetype::Quadruped(p) = &mut record.archetype {
        change(p);
    }
}

pub(super) fn edit_winged(record: &mut AvatarRecord, change: impl FnOnce(&mut WingedParams)) {
    if let Archetype::Winged(p) = &mut record.archetype {
        change(p);
    }
}
