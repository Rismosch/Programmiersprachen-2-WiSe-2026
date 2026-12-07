#![allow(non_snake_case)]

use typechecker::Term;
use typechecker::Type;
use typechecker::util;

fn main() {
    // let bindings extension
    eprintln!();
    eprintln!("let bindings extension:");
    derive(
        [("y", Type::funi(Type::Unit)), ("z", Type::Unit)],
        Term::letb(
            "x",
            Term::var("y"),
            Term::app(Term::var("x"), Term::var("z")),
        ),
    );

    // bidirectional typing
    eprintln!();
    eprintln!("bidirectional typing");

    eprintln!();
    eprintln!("variables:");
    infer([("x", Type::funi(Type::Unit))], Term::var("x"));
    check(
        [("x", Type::funi(Type::Unit))],
        Term::var("x"),
        Type::funi(Type::Unit),
    );

    infer([], Term::var("x"));
    check([("x", Type::Unit)], Term::var("x"), Type::funi(Type::Unit));

    eprintln!();
    eprintln!("abstraction:");
    infer([("y", Type::Unit)], Term::abs("x", None, Term::var("y")));
    infer(
        [("y", Type::Unit)],
        Term::abs("x", Some(Type::Unit), Term::var("y")),
    );
    check(
        [("y", Type::Unit)],
        Term::abs("x", None, Term::var("y")),
        Type::funi(Type::Unit),
    );
    check(
        [("y", Type::Unit)],
        Term::abs("x", Some(Type::funi(Type::Unit)), Term::var("y")),
        Type::funi(Type::Unit),
    );

    eprintln!();
    eprintln!("application:");
    infer(
        [("x", Type::funi(Type::Unit)), ("y", Type::Unit)],
        Term::app(Term::var("x"), Term::var("y")),
    );
    check(
        [("x", Type::funi(Type::Unit)), ("y", Type::Unit)],
        Term::app(Term::var("x"), Term::var("y")),
        Type::Unit,
    );

    eprintln!();
    eprintln!("let bindings:");
    infer(
        [("y", Type::funi(Type::Unit)), ("z", Type::Unit)],
        Term::letb(
            "x",
            Term::var("y"),
            Term::app(Term::var("x"), Term::var("z")),
        ),
    );
    check(
        [("y", Type::funi(Type::Unit)), ("z", Type::Unit)],
        Term::letb(
            "x",
            Term::var("y"),
            Term::app(Term::var("x"), Term::var("z")),
        ),
        Type::Unit,
    );
}

fn derive<'a>(gamma: impl AsRef<[(&'a str, Type)]>, t: Term) {
    let gamma = util::to_map(gamma);
    let formatted_term = util::format_term(&gamma, &t);

    let T_string = match t.derive_type(gamma) {
        Ok(T) => format!("{}", T),
        Err(error) => format!("[ERROR {}]", error),
    };

    eprintln!("{} : {}", formatted_term, T_string,);
}

fn infer<'a>(gamma: impl AsRef<[(&'a str, Type)]>, t: Term) {
    let gamma = util::to_map(gamma);
    let formatted_term = util::format_term(&gamma, &t);

    let T_string = match t.infer_type(gamma) {
        Ok(T) => format!("{}", T),
        Err(error) => format!("[ERROR {}]", error),
    };

    eprintln!("{} => {}", formatted_term, T_string,);
}

fn check<'a>(gamma: impl AsRef<[(&'a str, Type)]>, t: Term, expected: Type) {
    let gamma = util::to_map(gamma);
    let formatted_term = util::format_term(&gamma, &t);

    eprintln!("{} <= {}", formatted_term, expected,);

    match t.check_type(gamma, expected.clone()) {
        Ok(()) => eprintln!("ok"),
        Err(error) => eprintln!("ERROR {}", error),
    }
}
