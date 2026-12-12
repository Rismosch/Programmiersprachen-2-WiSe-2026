#![allow(non_snake_case)]

use typechecker::Term;
use typechecker::Type;

fn main() {
    // bidirectional typing
    eprintln!();
    eprintln!("constraint-based typing:");

    Harness::infer_constraint_based(
        [],
        Term::app(
            Term::abs(
                "f",
                None,
                Term::abs("x", None, Term::app(Term::var("f"), Term::Unit)),
            ),
            Term::abs("y", None, Term::var("y")),
        ),
    );

    Harness::infer_constraint_based(
        [],
        Term::app(
            Term::abs(
                "f",
                None,
                Term::abs("x", Some(Type::Unit), Term::app(Term::var("f"), Term::Unit)),
            ),
            Term::abs("y", None, Term::var("y")),
        ),
    );

    Harness::infer_constraint_based(
        [],
        Term::app(
            Term::abs(
                "f",
                None,
                Term::abs("x", None, Term::app(Term::var("f"), Term::Unit)),
            ),
            Term::abs("y", Some(Type::funi(Type::Unit)), Term::var("y")),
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
