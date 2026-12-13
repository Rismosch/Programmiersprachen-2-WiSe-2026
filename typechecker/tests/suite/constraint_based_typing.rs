#![allow(non_snake_case)]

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

#[test]
fn should_infer_sequence() {
    let gamma = util::to_map([]);
    let term = Term::seq(Term::Unit, Term::abs("x", None, Term::var("x")));
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    let Type::Function(T1, T2) = inferred else {
        panic!();
    };

    let Type::UnificationVariable(i) = *T1 else {
        panic!();
    };

    let Type::UnificationVariable(j) = *T2 else {
        panic!();
    };

    assert_eq!(i, j);
}

#[test]
fn should_not_infer_ill_formed_sequence() {
    let gamma = util::to_map([]);
    let term = Term::seq(Term::abs("x", None, Term::var("x")), Term::Unit);
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_ascription() {
    let gamma = util::to_map([("x", Type::Unit)]);
    let term = Term::asc(Term::var("x"), Type::Unit);
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_not_infer_ill_ascription() {
    let gamma = util::to_map([("x", Type::Unit)]);
    let term = Term::asc(Term::var("x"), Type::funi(Type::Unit));
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_let_binding() {
    let gamma = util::to_map([]);
    let term = Term::letb(
        "x",
        Term::Unit,
        Term::app(Term::abs("y", None, Term::var("y")), Term::var("x")),
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_not_infer_ill_formed_let_binding() {
    let gamma = util::to_map([]);
    let term = Term::letb(
        "x",
        Term::Unit,
        Term::app(
            Term::abs("y", Some(Type::funi(Type::Unit)), Term::var("y")),
            Term::var("x"),
        ),
    );
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_pair() {
    let gamma = util::to_map([]);
    let term = Term::pair(
        Term::Unit,
        Term::abs("x", None, Term::var("x")),
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    let Type::Product(T1, T2) = inferred else {
        panic!();
    };

    assert_eq!(*T1, Type::Unit);

    let Type::Function(T1, T2) = *T2 else {
        panic!();
    };

    let Type::UnificationVariable(i) = *T1 else {
        panic!();
    };

    let Type::UnificationVariable(j) = *T2 else {
        panic!();
    };

    assert_eq!(i, j);
}

#[test]
fn should_not_infer_pair_projection_0() {
    let gamma = util::to_map([]);
    let term = Term::proj(Term::pair(
        Term::Unit,
        Term::abs("x", None, Term::var("x")),
    ), 0);
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_pair_projection_1() {
    let gamma = util::to_map([]);
    let term = Term::proj(Term::pair(
        Term::Unit,
        Term::abs("x", None, Term::var("x")),
    ), 1);
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_infer_pair_projection_2() {
    let gamma = util::to_map([]);
    let term = Term::proj(Term::pair(
        Term::Unit,
        Term::abs("x", None, Term::var("x")),
    ), 2);
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    let Type::Function(T1, T2) = inferred else {
        panic!();
    };

    let Type::UnificationVariable(i) = *T1 else {
        panic!();
    };

    let Type::UnificationVariable(j) = *T2 else {
        panic!();
    };

    assert_eq!(i, j);
}

#[test]
fn should_not_infer_pair_projection_3() {
    let gamma = util::to_map([]);
    let term = Term::proj(Term::pair(
        Term::Unit,
        Term::abs("x", None, Term::var("x")),
    ), 3);
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_tuple() {
    let gamma = util::to_map([]);
    let term = Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]);
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    let Type::Tuple(Ts) = inferred else {
        panic!();
    };

    assert_eq!(Ts.len(), 2);
    let T1 = Ts[0].clone();
    let T2 = Ts[1].clone();

    assert_eq!(T1, Type::Unit);

    let Type::Function(T1, T2) = T2 else {
        panic!();
    };

    let Type::UnificationVariable(i) = *T1 else {
        panic!();
    };

    let Type::UnificationVariable(j) = *T2 else {
        panic!();
    };

    assert_eq!(i, j);
}

#[test]
fn should_not_infer_tuple_projection_0() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        0,
    );
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_tuple_projection_1() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        1,
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_infer_tuple_projection_2() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        2,
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();

    let Type::Function(T1, T2) = inferred else {
        panic!();
    };

    let Type::UnificationVariable(i) = *T1 else {
        panic!();
    };

    let Type::UnificationVariable(j) = *T2 else {
        panic!();
    };

    assert_eq!(i, j);
}

#[test]
fn should_not_infer_tuple_projection_3() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        3,
    );
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_not_infer_ill_projection() {
    let gamma = util::to_map([]);
    let term = Term::proj(Term::Unit, 1);
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}
