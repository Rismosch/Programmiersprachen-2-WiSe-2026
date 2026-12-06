use typechecker::Term;
use typechecker::Type;
use typechecker::TypeErrorKind;
use typechecker::util;

#[test]
fn should_derive_well_formed_terms_1() {
    let gamma = util::to_map([("x", Type::Unit)]);
    let term = Term::var("x");
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_derive_well_formed_terms_2() {
    let gamma = util::to_map([]);
    let term = Term::abs("x", Some(Type::Unit), Term::var("x"));
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::identity_fun(Type::Unit));
}

#[test]
fn should_derive_well_formed_terms_3() {
    let gamma = util::to_map([("y", Type::Unit)]);
    let term = Term::app(
        Term::abs("x", Some(Type::Unit), Term::var("x")),
        Term::var("y"),
    );
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_derive_well_formed_terms_4() {
    let gamma = util::to_map([("x", Type::identity_fun(Type::Unit)), ("y", Type::Unit)]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_1() {
    let gamma = util::to_map([]);
    let term = Term::abs("x", Some(Type::Unit), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_2() {
    let gamma = util::to_map([("x", Type::Unit)]);
    let term = Term::abs("x", Some(Type::Unit), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_3() {
    let gamma = util::to_map([("x", Type::Unit), ("y", Type::Unit)]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_4() {
    let gamma = util::to_map([
        ("x", Type::identity_fun(Type::Unit)),
        ("y", Type::identity_fun(Type::Unit)),
    ]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

#[test]
fn should_derive_well_formed_sequence_1() {
    let gamma = util::to_map([("x", Type::Unit), ("y", Type::Unit)]);
    let term = Term::seq(Term::var("x"), Term::var("y"));
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_derive_well_formed_sequence_2() {
    let gamma = util::to_map([("y", Type::Unit)]);
    let term = Term::seq(
        Term::app(
            Term::abs("x", Some(Type::Unit), Term::var("x")),
            Term::var("y"),
        ),
        Term::abs("x", Some(Type::Unit), Term::var("x")),
    );
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::identity_fun(Type::Unit));
}

#[test]
fn should_return_error_when_deriving_malformed_sequence() {
    let gamma = util::to_map([("x", Type::identity_fun(Type::Unit)), ("y", Type::Unit)]);
    let term = Term::seq(Term::var("x"), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}
