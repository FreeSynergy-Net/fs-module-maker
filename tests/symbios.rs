//! The symbios maker keeps every rule of the maker kit, builds a body of each kind, and rerolls the same way twice.

use fs_module_maker::kit::maker_rules;
use fs_module_maker::symbios::SymbiosMaker;
use fs_module_maker::{Being, MakeModel, Seed};

#[test]
fn keeps_every_rule_of_the_kit() {
    for rule in maker_rules().iter() {
        assert_eq!(rule.check(&SymbiosMaker), Ok(()), "rule {}", rule.key());
    }
}

#[test]
fn every_kind_starts_with_a_text_and_a_reroll_is_stable() {
    for being in SymbiosMaker.beings() {
        let start = SymbiosMaker.start(&being).expect("start");
        assert!(SymbiosMaker.text(&start).is_ok(), "{being}");
        let a = SymbiosMaker.reroll(&start, Seed::new(7)).expect("a");
        let b = SymbiosMaker.reroll(&start, Seed::new(7)).expect("b");
        assert_eq!(a, b, "{being}");
        assert_ne!(
            SymbiosMaker.text(&a).expect("text"),
            SymbiosMaker.text(&start).expect("text"),
            "{being}: the roll changed nothing"
        );
    }
}

#[test]
fn a_height_is_made_at_true_size() {
    let humanoid = Being::named("humanoid");
    let tall = SymbiosMaker
        .start(&humanoid)
        .expect("start")
        .with(&fs_module_maker::ParameterKey::named("height"), 2000);
    let short = SymbiosMaker
        .start(&humanoid)
        .expect("start")
        .with(&fs_module_maker::ParameterKey::named("height"), 1400);
    assert_ne!(SymbiosMaker.text(&tall), SymbiosMaker.text(&short));
}

#[test]
fn a_share_code_comes_back_as_the_recipe_it_describes_and_a_stranger_is_refused() {
    use fs_module_maker::symbios::{CodeError, MAX_CODE_CHARS};
    for being in SymbiosMaker.beings() {
        let start = SymbiosMaker.start(&being).expect("start");
        let code = SymbiosMaker.text(&start).expect("text");
        let back = SymbiosMaker
            .recipe_of_code(code.as_str())
            .expect("code read");
        assert_eq!(back.being(), &being);
        assert!(SymbiosMaker.check(&back).is_ok(), "{being}");
    }
    assert_eq!(
        SymbiosMaker.recipe_of_code(&"A".repeat(MAX_CODE_CHARS + 1)),
        Err(CodeError::TooLong)
    );
    assert!(matches!(
        SymbiosMaker.recipe_of_code("not a code!"),
        Err(CodeError::Malformed(_))
    ));
}

#[test]
fn a_text_far_over_the_cap_is_refused_by_its_byte_length_and_a_malformed_reason_is_one_short_line()
{
    use fs_module_maker::symbios::{CodeError, MAX_CODE_CHARS};
    // four bytes per character: over the byte bound before any character is counted
    assert_eq!(
        SymbiosMaker.recipe_of_code(&"\u{1F600}".repeat(MAX_CODE_CHARS + 1)),
        Err(CodeError::TooLong)
    );
    assert_eq!(
        SymbiosMaker.recipe_of_code(&"A".repeat(MAX_CODE_CHARS * 4 + 1)),
        Err(CodeError::TooLong)
    );
    let Err(CodeError::Malformed(why)) = SymbiosMaker.recipe_of_code("not a code!") else {
        panic!("a stranger text is malformed")
    };
    assert!(!why.contains('\n') && why.chars().count() <= 200, "{why}");
}
