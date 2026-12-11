use typechecker::ConstraintBasedTyping;
use typechecker::Term;
use typechecker::Type;
use typechecker::util;

#[test]
fn should_infer_on_well_formed_term() {
    let gamma = util::to_map([]);
    let term = Term::app(
        Term::abs(
            "f",
            None,
            Term::abs("x", Some(Type::Unit), Term::app(Term::var("f"), Term::Unit)),
        ),
        Term::abs("y", None, Term::var("y")),
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert!(inferred == Type::Unit);
}
