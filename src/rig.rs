//! Pattern: Strategy - the skeleton of a being: the one small object that rigs a made OR an imported model.

use crate::{Being, MakeError};

/// One bone of a skeleton: its name by the humanoid bone list and the position of its parent in the [`Rig`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bone {
    name: String,
    parent: Option<usize>,
}

impl Bone {
    /// The bone name (`hips`, `leftUpperArm`).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The position of the parent bone in the rig; `None` for the root.
    #[must_use]
    pub fn parent(&self) -> Option<usize> {
        self.parent
    }
}

/// A skeleton: bones, parents always before their children.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rig {
    bones: Vec<Bone>,
}

impl Rig {
    /// The bones.
    #[must_use]
    pub fn bones(&self) -> &[Bone] {
        &self.bones
    }

    /// The position of a bone by name.
    #[must_use]
    pub fn position(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }
}

/// Pattern: Strategy - builds the skeleton of a kind of being. Composed into a generator, and used by the import path of people's
/// own models, so there is ONE rigging code.
pub trait Rigger {
    /// The skeleton of this kind of being.
    ///
    /// # Errors
    /// [`MakeError::NotRiggable`].
    fn rig(&self, being: &Being) -> Result<Rig, MakeError>;
}

/// The humanoid skeleton of the VRM 1.0 humanoid bone list (the standard's required bones), for beings named `humanoid`.
#[derive(Clone, Copy, Debug, Default)]
pub struct HumanoidRigger;

/// The required humanoid bones with the name of their parent, parents first.
const HUMANOID: [(&str, Option<&str>); 15] = [
    ("hips", None),
    ("spine", Some("hips")),
    ("head", Some("spine")),
    ("leftUpperArm", Some("spine")),
    ("leftLowerArm", Some("leftUpperArm")),
    ("leftHand", Some("leftLowerArm")),
    ("rightUpperArm", Some("spine")),
    ("rightLowerArm", Some("rightUpperArm")),
    ("rightHand", Some("rightLowerArm")),
    ("leftUpperLeg", Some("hips")),
    ("leftLowerLeg", Some("leftUpperLeg")),
    ("leftFoot", Some("leftLowerLeg")),
    ("rightUpperLeg", Some("hips")),
    ("rightLowerLeg", Some("rightUpperLeg")),
    ("rightFoot", Some("rightLowerLeg")),
];

impl Rigger for HumanoidRigger {
    fn rig(&self, being: &Being) -> Result<Rig, MakeError> {
        if *being != Being::HUMANOID {
            return Err(MakeError::NotRiggable(being.clone()));
        }
        let bones = HUMANOID
            .iter()
            .map(|(name, parent)| Bone {
                name: (*name).to_owned(),
                parent: parent.and_then(|p| HUMANOID.iter().position(|(n, _)| *n == p)),
            })
            .collect();
        Ok(Rig { bones })
    }
}
