#![allow(non_snake_case)]

use typechecker::Term;
use typechecker::Type;
use typechecker::util;

fn main() {
    // let bindings extension
    eprintln!();
    eprintln!("let bindings extension:");
    derive(
        [("y", Type::identity_fun(Type::Unit)), ("z", Type::Unit)],
        Term::letb(
            "x",
            Term::var("y"),
            Term::app(Term::var("x"), Term::var("z")),
        ),
    );

    // bidirectional typing
    eprintln!();
    eprintln!("bidirectional typing:");

    infer([("x", Type::identity_fun(Type::Unit))], Term::var("x"));
    check(
        [("x", Type::identity_fun(Type::Unit))],
        Term::var("x"),
        Type::identity_fun(Type::Unit),
    );

    infer([], Term::var("x"));
    check(
        [("x", Type::Unit)],
        Term::var("x"),
        Type::identity_fun(Type::Unit),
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

    match t.check_type(expected.clone(), gamma) {
        Ok(()) => eprintln!("ok"),
        Err(error) => eprintln!("ERROR {}", error),
    }
}
