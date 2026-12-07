use typechecker::Term;
use typechecker::Type;
use typechecker::TypeErrorKind;
use typechecker::util;

//==============================================================================
// derive well formed
//==============================================================================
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
    assert!(derived == Type::funi(Type::Unit));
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
    let gamma = util::to_map([("x", Type::funi(Type::Unit)), ("y", Type::Unit)]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

//==============================================================================
// derive malformed
//==============================================================================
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
    let gamma = util::to_map([("x", Type::funi(Type::Unit)), ("y", Type::funi(Type::Unit))]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

//==============================================================================
// bidirectional typing
//==============================================================================
#[test]
fn should_infer_well_formed_terms_1() {
    let gamma = util::to_map([("x", Type::funi(Type::Unit))]);
    let term = Term::var("x");
    let inferred = term.infer_type(gamma).unwrap();
    assert!(inferred == Type::funi(Type::Unit));
}

#[test]
fn should_infer_well_formed_terms_2() {
    let gamma = util::to_map([("y", Type::Unit)]);
    let term = Term::abs("x", Some(Type::Unit), Term::var("y"));
    let inferred = term.infer_type(gamma).unwrap();
    assert!(inferred == Type::funi(Type::Unit));
}

#[test]
fn should_infer_well_formed_terms_3() {
    let gamma = util::to_map([("x", Type::funi(Type::Unit)), ("y", Type::Unit)]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let inferred = term.infer_type(gamma).unwrap();
    assert!(inferred == Type::Unit);
}

#[test]
fn should_check_well_formed_terms_1() {
    let gamma = util::to_map([("x", Type::funi(Type::Unit))]);
    let term = Term::var("x");
    let result = term.check_type(gamma, Type::funi(Type::Unit));
    assert!(result.is_ok());
}

#[test]
fn should_check_well_formed_terms_2() {
    let gamma = util::to_map([("y", Type::Unit)]);
    let term = Term::abs("x", None, Term::var("y"));
    let result = term.check_type(gamma, Type::funi(Type::Unit));
    assert!(result.is_ok());
}

#[test]
fn should_check_well_formed_terms_3() {
    let gamma = util::to_map([("x", Type::funi(Type::Unit)), ("y", Type::Unit)]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let result = term.check_type(gamma, Type::Unit);
    assert!(result.is_ok());
}

#[test]
fn should_return_error_when_inferring_malformed_terms_1() {
    let gamma = util::to_map([]);
    let term = Term::var("x");
    let error = term.infer_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Infer);
}

#[test]
fn should_return_error_when_inferring_malformed_terms_2() {
    let gamma = util::to_map([("y", Type::Unit)]);
    let term = Term::abs("x", None, Term::var("y"));
    let error = term.infer_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Infer);
}

#[test]
fn should_return_error_when_checking_malformed_terms_1() {
    let gamma = util::to_map([("x", Type::Unit)]);
    let term = Term::var("x");
    let error = term.check_type(gamma, Type::funi(Type::Unit)).unwrap_err();
    assert!(error.kind == TypeErrorKind::Check);
}

#[test]
fn should_return_error_when_checking_malformed_terms_2() {
    let gamma = util::to_map([("y", Type::Unit)]);
    let term = Term::abs("x", Some(Type::funi(Type::Unit)), Term::var("y"));
    let error = term.check_type(gamma, Type::funi(Type::Unit)).unwrap_err();
    assert!(error.kind == TypeErrorKind::Check);
}

//==============================================================================
// sequence extension
//==============================================================================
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
    assert!(derived == Type::funi(Type::Unit));
}

#[test]
fn should_return_error_when_deriving_malformed_sequence() {
    let gamma = util::to_map([("x", Type::funi(Type::Unit)), ("y", Type::Unit)]);
    let term = Term::seq(Term::var("x"), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

//==============================================================================
// let bindings extension
//==============================================================================
#[test]
fn should_derive_well_formed_let_binding() {
    let gamma = util::to_map([("y", Type::funi(Type::Unit)), ("z", Type::Unit)]);
    let term = Term::letb(
        "x",
        Term::var("y"),
        Term::app(Term::var("x"), Term::var("z")),
    );
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_infer_well_formed_let_binding() {
    let gamma = util::to_map([("y", Type::funi(Type::Unit)), ("z", Type::Unit)]);
    let term = Term::letb("x", Term::var("y"), Term::var("z"));
    let inferred = term.infer_type(gamma).unwrap();
    assert!(inferred == Type::Unit);
}

#[test]
fn should_check_well_formed_let_binding() {
    let gamma = util::to_map([("y", Type::funi(Type::Unit)), ("z", Type::Unit)]);
    let term = Term::letb("x", Term::var("y"), Term::var("z"));
    let result = term.check_type(gamma, Type::Unit);
    assert!(result.is_ok());
}
