//! The null maker keeps every rule; the same loop is the test of every real maker. And: a registry holds it by key; the humanoid
//! rigger builds a skeleton whose parents come first.

use fs_module_maker::kit::maker_rules;
use fs_module_maker::{Being, HumanoidRigger, MakeError, Makers, NullMaker, ParameterKey, Rigger};

#[test]
fn null_maker_keeps_every_rule() {
    for rule in maker_rules().iter() {
        assert_eq!(rule.check(&NullMaker), Ok(()), "rule {}", rule.key());
    }
}

#[test]
fn a_maker_is_found_by_its_key_and_a_second_one_under_the_key_is_refused() {
    let mut makers = Makers::new();
    makers.register(Box::new(NullMaker)).expect("first");
    assert!(makers.register(Box::new(NullMaker)).is_err());
    let found = makers.get("null").expect("found");
    let start = found.start(&Being::BOX).expect("start");
    assert_eq!(start.value(&ParameterKey::named("height")), Some(500));
}

#[test]
fn the_humanoid_rig_has_parents_before_children_and_refuses_other_beings() {
    let rig = HumanoidRigger.rig(&Being::HUMANOID).expect("rig");
    assert_eq!(rig.bones().len(), 15);
    for (at, bone) in rig.bones().iter().enumerate() {
        assert!(bone.parent().is_none_or(|p| p < at), "{}", bone.name());
    }
    assert_eq!(
        rig.bones().iter().filter(|b| b.parent().is_none()).count(),
        1
    );
    assert_eq!(
        HumanoidRigger.rig(&Being::named("horse")),
        Err(MakeError::NotRiggable(Being::named("horse")))
    );
}
