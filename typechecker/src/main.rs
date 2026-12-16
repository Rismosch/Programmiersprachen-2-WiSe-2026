#![allow(non_snake_case)]

use typechecker::Term;
use typechecker::Type;

fn main() {
    // references
    eprintln!();
    eprintln!("references:");

    Harness::infer_constraint_based([], Term::reference(Term::Unit));

    Harness::infer_constraint_based([], Term::deref(Term::reference(Term::Unit)));

    Harness::infer_constraint_based([], Term::assign(Term::reference(Term::Unit), Term::Unit));

    Harness::infer_constraint_based([], Term::Location(42));

    // evaluation
    eprintln!();
    eprintln!("evaluation:");

    Harness::infer_constraint_based(
        [],
        Term::letb(
            "f",
            Term::abs("x", Some(Type::Nat), Term::succ(Term::var("x"))),
            Term::letb(
                "y",
                Term::reference(Term::Number(1)),
                Term::seq(&[
                    Term::assign(
                        Term::var("y"),
                        Term::app(Term::var("f"), Term::deref(Term::var("y"))),
                    ),
                    Term::assign(
                        Term::var("y"),
                        Term::app(Term::var("f"), Term::deref(Term::var("y"))),
                    ),
                    Term::deref(Term::var("y")),
                ]),
            ),
        ),
    );
}

mod Harness {
    use typechecker::BidirectionalTyping;
    use typechecker::ConstraintBasedTyping;
    use typechecker::Term;
    use typechecker::Type;
    use typechecker::util;

    #[allow(dead_code)]
    pub fn infer_bidirectional<'a>(gamma: impl AsRef<[(&'a str, Type)]>, t: Term) {
        let gamma = util::to_map(gamma);
        let formatted_term = util::format_term(&gamma, &t);

        let result = BidirectionalTyping::infer(t, gamma);
        let T_string = match result {
            Ok(T) => format!("{}", T),
            Err(error) => format!("[ERROR {}]", error),
        };

        eprintln!("{} => {}", formatted_term, T_string,);
    }

    #[allow(dead_code)]
    pub fn check_bidirectional<'a>(gamma: impl AsRef<[(&'a str, Type)]>, t: Term, expected: Type) {
        let gamma = util::to_map(gamma);
        let formatted_term = util::format_term(&gamma, &t);

        eprintln!("{} <= {}", formatted_term, expected,);

        let result = BidirectionalTyping::check(t, gamma, expected);
        match result {
            Ok(()) => eprintln!("ok"),
            Err(error) => eprintln!("ERROR {}", error),
        }
    }

    #[allow(dead_code)]
    pub fn infer_constraint_based<'a>(gamma: impl AsRef<[(&'a str, Type)]>, t: Term) {
        let gamma = util::to_map(gamma);
        let formatted_term = util::format_term(&gamma, &t);

        let result = ConstraintBasedTyping::infer(t, gamma);
        let T_string = match result {
            Ok(T) => format!("{}", T),
            Err(error) => format!("[ERROR {}]", error),
        };

        eprintln!("{} : {}", formatted_term, T_string,);
    }
}
