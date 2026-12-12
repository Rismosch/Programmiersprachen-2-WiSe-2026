use typechecker::ConstraintBasedTyping;
use typechecker::Term;
use typechecker::Type;
use typechecker::TypeErrorKind;
use typechecker::util;

#[test]
fn should_infer_on_well_formed_term_1() {
    let gamma = util::to_map([]);
    let term = Term::app(
        Term::abs(
            "f",
            None,
            Term::abs("x", None, Term::app(Term::var("f"), Term::Unit)),
        ),
        Term::abs("y", None, Term::var("y")),
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    let Type::Function(T1, T2) = inferred else {
        panic!();
    };

    assert!(matches!(*T1, Type::UnificationVariable(_)));
    assert_eq!(*T2, Type::Unit);
}

#[test]
fn should_infer_on_well_formed_term_2() {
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
    assert_eq!(inferred, Type::funi(Type::Unit));
}

#[test]
fn should_fail_on_ill_formed_term() {
    let gamma = util::to_map([]);
    let term = Term::app(
        Term::abs(
            "f",
            None,
            Term::abs("x", None, Term::app(Term::var("f"), Term::Unit)),
        ),
        Term::abs("y", Some(Type::funi(Type::Unit)), Term::var("y")),
    );
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);

}
