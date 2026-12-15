#![allow(non_snake_case)]

use typechecker::Term;
use typechecker::Type;

fn main() {
    // constraint-based typing
    eprintln!();
    eprintln!("constraint-based typing!");

    // TAPL with Unit type
    eprintln!();
    eprintln!("TAPL with Unit type:");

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
                Term::abs("x", Some(Type::funi(Type::Unit)), Term::app(Term::var("f"), Term::Unit)),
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

    // sequence
    eprintln!();
    eprintln!("sequence extension:");

    Harness::infer_constraint_based(
        [],
        Term::seq(Term::Unit, Term::abs("x", Some(Type::Unit), Term::var("x"))),
    );

    Harness::infer_constraint_based(
        [],
        Term::seq(Term::abs("x", Some(Type::Unit), Term::var("x")), Term::Unit),
    );

    // ascription
    eprintln!();
    eprintln!("ascription:");

    Harness::infer_constraint_based([("x", Type::Unit)], Term::asc(Term::var("x"), Type::Unit));

    Harness::infer_constraint_based(
        [("x", Type::Unit)],
        Term::asc(Term::var("x"), Type::funi(Type::Unit)),
    );

    // let binding
    eprintln!();
    eprintln!("let binding extension:");

    Harness::infer_constraint_based(
        [],
        Term::letb(
            "x",
            Term::Unit,
            Term::app(Term::abs("y", None, Term::var("y")), Term::var("x")),
        ),
    );

    Harness::infer_constraint_based(
        [],
        Term::letb(
            "x",
            Term::Unit,
            Term::app(
                Term::abs("y", Some(Type::funi(Type::Unit)), Term::var("y")),
                Term::var("x"),
            ),
        ),
    );

    // pairs
    eprintln!();
    eprintln!("pairs:");

    Harness::infer_constraint_based(
        [],
        Term::pair(Term::Unit, Term::abs("x", Some(Type::Unit), Term::var("x"))),
    );

    for i in 0..=3 {
        Harness::infer_constraint_based(
            [],
            Term::proj(
                Term::pair(Term::Unit, Term::abs("x", Some(Type::Unit), Term::var("x"))),
                i,
            ),
        );
    }

    eprintln!();

    Harness::infer_constraint_based([], Term::proj(Term::Unit, 1));

    // tuples
    eprintln!();
    eprintln!("tuples:");

    Harness::infer_constraint_based(
        [],
        Term::app(
            Term::abs("x", None, Term::var("x")),
            Term::tuple([Term::Unit, Term::abs("y", Some(Type::Unit), Term::var("y"))]),
        ),
    );

    for i in 0..=3 {
        Harness::infer_constraint_based(
            [],
            Term::proj(
                Term::app(
                    Term::abs("x", None, Term::var("x")),
                    Term::tuple([Term::Unit, Term::abs("y", Some(Type::Unit), Term::var("y"))]),
                ),
                i,
            ),
        );
    }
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
