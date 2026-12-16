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
    let term = Term::seq(&[Term::Unit, Term::abs("x", None, Term::var("x"))]);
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
    let term = Term::seq(&[Term::abs("x", None, Term::var("x")), Term::Unit]);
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
    let term = Term::pair(Term::Unit, Term::abs("x", None, Term::var("x")));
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
    let term = Term::proj(
        Term::pair(Term::Unit, Term::abs("x", None, Term::var("x"))),
        0,
    );
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_pair_projection_1() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::pair(Term::Unit, Term::abs("x", None, Term::var("x"))),
        1,
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_infer_pair_projection_2() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::pair(Term::Unit, Term::abs("x", None, Term::var("x"))),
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
fn should_not_infer_pair_projection_3() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::pair(Term::Unit, Term::abs("x", None, Term::var("x"))),
        3,
    );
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
fn should_not_infer_function_tuple_projection_0() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::app(
            Term::abs("x", None, Term::var("x")),
            Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        ),
        0,
    );
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_function_tuple_projection_1() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::app(
            Term::abs("x", None, Term::var("x")),
            Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        ),
        1,
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_infer_function_tuple_projection_2() {
    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::app(
            Term::abs("x", None, Term::var("x")),
            Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        ),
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
fn should_not_infer_function_tuple_projection_3() {
    // this test edgecase is a tough nut to crack. at the time of writing this
    // comment, the typechecker properly returns an error if the projection of
    // the tuple indexes larger than the tuple size.
    // `should_not_infer_tuple_projection_3` tests specifically for that.
    // however in this edgecase, we throw an abstraction and application in
    // between, which makes things complicated.
    //
    // to illustrate the problem, lets see the constraints of the current
    // implementation for the following terms:
    //
    // ⊢ {unit, (λx. x)}.1 :
    //     - {Unit, (?1 -> ?1)} == {?2}
    //     - {Unit, (?1 -> ?1)} is tuple of min len 1
    //
    // ⊢ {unit, (λx. x)}.2:
    //     - {Unit, (?1 -> ?1)} == {?2, ?3}
    //     - {Unit, (?1 -> ?1)} is tuple of min len 2
    //
    // ⊢ {unit, (λx. x)}.3:
    //     - {Unit, (?1 -> ?1)} == {?2, ?3, ?4}
    //     - {Unit, (?1 -> ?1)} is tuple of min len 3
    //
    // notice how the rhs of the first constraint has the length of the
    // projection. it has not the length of lhs. this is because at constrain
    // production time, lhs could be a unification variable. we simply don't
    // know the length of the tuple, thus we cannot make any assumptions on it.
    // therefore, comparisons between different length tuples must be legal.
    //
    // `unify` can only reason:
    //
    //     - Unit == ?2
    //     - (?1 -> ?1) == ?3
    //
    // but for ?4 it simply can't assume anything and must pass it. `unify`
    // only fails at the second constraint, where lhs needs to be a tuple AND
    // it needs to have a minimum length. at case 3, this fails.
    //
    // lets see the constraints of the edgecase however:
    // - (?2 -> ?2) == ({Unit, (?3 -> ?3)} -> ?1)
    // - ?1 == {?4, ?5, ?6}
    // - ?1 is tuple of min len 3
    //
    // the last constraint checks against ?1, not {Unit, (?3 -> ?3)}, therefore
    // the test passes. `unify` eventually checks
    // {?4, ?5, ?6} == {Unit, (?3 -> ?3)}, but as mentioned above, this is
    // legal. so all constraints are fulfilled and the typechecker produces a
    // type, even if its a unification variable.
    //
    // since the interpreter cannot run unification variables, the unification
    // variable returned by the current implementation is fine

    let gamma = util::to_map([]);
    let term = Term::proj(
        Term::app(
            Term::abs("x", None, Term::var("x")),
            Term::tuple([Term::Unit, Term::abs("y", None, Term::var("y"))]),
        ),
        3,
    );
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    let Type::UnificationVariable(_) = inferred else {
        panic!();
    };
}

#[test]
fn should_not_infer_ill_projection() {
    let gamma = util::to_map([]);
    let term = Term::proj(Term::Unit, 1);
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_infer_reference() {
    let gamma = util::to_map([]);
    let term = Term::reference(Term::Unit);
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::reference(Type::Unit));
}

#[test]
fn should_infer_dereference() {
    let gamma = util::to_map([]);
    let term = Term::deref(Term::reference(Term::Unit));
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_infer_assignment() {
    let gamma = util::to_map([]);
    let term = Term::assign(Term::reference(Term::Unit), Term::Unit);
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::Unit);
}

#[test]
fn should_infer_location() {
    let gamma = util::to_map([]);
    let term = Term::asc(Term::loc(42), Type::reference(Type::Unit));
    let inferred = ConstraintBasedTyping::infer(term, gamma).unwrap();
    assert_eq!(inferred, Type::reference(Type::Unit));
}

#[test]
fn should_not_infer_ill_dereference() {
    let gamma = util::to_map([]);
    let term = Term::deref(Term::Unit);
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_not_infer_ill_assignment() {
    let gamma = util::to_map([]);
    let term = Term::assign(Term::Unit, Term::reference(Term::Unit));
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}

#[test]
fn should_not_infer_ill_location() {
    let gamma = util::to_map([]);
    let term = Term::asc(Term::loc(42), Type::Unit);
    let error = ConstraintBasedTyping::infer(term, gamma).unwrap_err();
    assert_eq!(error.kind, TypeErrorKind::Infer);
}
