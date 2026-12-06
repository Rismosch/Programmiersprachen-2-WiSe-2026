#![allow(non_snake_case)]
use std::collections::HashMap;

//==============================================================================
// definitions
//==============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
enum Type {
    Unit,
    Function(Box<Type>, Box<Type>),
}

impl Type {
    pub fn fun(T1: Type, T2: Type) -> Self {
        Self::Function(Box::new(T1), Box::new(T2))
    }

    pub fn identity_fun(T: Type) -> Self {
        Self::fun(T.clone(), T)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Term {
    Variable(String),
    Abstraction {
        x: String,
        T: Type,
        t: Box<Term>,
    },
    Application {
        t1: Box<Term>,
        t2: Box<Term>,
    },
    Sequence {
        t1: Box<Term>,
        t2: Box<Term>,
    },
    LetBinding {
        x: String,
        t1: Box<Term>,
        t2: Box<Term>,
    },
}

impl Term {
    pub fn var(x: impl AsRef<str>) -> Self {
        Self::Variable(x.as_ref().to_string())
    }

    pub fn abs(x: impl AsRef<str>, T: Type, t: Term) -> Self {
        Self::Abstraction {
            x: x.as_ref().to_string(),
            T,
            t: Box::new(t),
        }
    }

    pub fn app(t1: Term, t2: Term) -> Self {
        Self::Application {
            t1: Box::new(t1),
            t2: Box::new(t2),
        }
    }

    pub fn seq(t1: Term, t2: Term) -> Self {
        Self::Sequence {
            t1: Box::new(t1),
            t2: Box::new(t2),
        }
    }

    pub fn letb(x: impl AsRef<str>, t1: Term, t2: Term) -> Self {
        Self::LetBinding {
            x: x.as_ref().to_string(),
            t1: Box::new(t1),
            t2: Box::new(t2),
        }
    }
}

//==============================================================================
// trait impls
//==============================================================================
impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unit => write!(f, "unit"),
            Self::Function(lhs, rhs) => {
                write!(f, "({} -> {})", lhs, rhs)
            }
        }
    }
}

impl std::fmt::Display for Term {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Variable(x) => write!(f, "{}", x),
            Self::Abstraction { x, T, t } =>
                write!(f, "(λ{} : {}.{})", x, T, t),
            Self::Application { t1, t2 } => write!(f, "({} {})", t1, t2),
            Self::Sequence { t1, t2 } => write!(f, "({}; {})", t1, t2),
            Self::LetBinding { x, t1, t2 } => write!(f, "let {}={} in {}", x, t1, t2),
        }
    }
}

//==============================================================================
// errors
//==============================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeErrorKind {
    Derive,
    Infer,
    Check,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeError{
    kind: TypeErrorKind,
    message: String,
}

impl std::fmt::Display for TypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {

        let verb = match self.kind {
            TypeErrorKind::Derive => "derive",
            TypeErrorKind::Infer => "infer",
            TypeErrorKind::Check => "check",
        };

        write!(f, "failed to {} type: {}", verb, self.message)
    }
}

impl std::error::Error for TypeError {}

impl TypeError {
    fn new<T>(kind: TypeErrorKind, message: impl AsRef<str>) -> Result<T, Self> {
        Err(Self{
            kind,
            message: message.as_ref().to_string()
        })
    }

    fn derive<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Derive, message)
    }

    fn infer<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Infer, message)
    }

    fn check<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Check, message)
    }
}

//==============================================================================
// typechecker
//==============================================================================
impl Term {
    /// assume `self` to be well typed and derive its type
    fn derive_type(
        &self,
        mut gamma: HashMap<String, Type>,
    ) -> Result<Type, TypeError> {
        match self {
            Self::Variable(variable) => match gamma.get(variable) {
                Some(variable_type) => Ok(variable_type.clone()),
                None => TypeError::derive(format!(
                    "expected variable `{}` to be found in context, but was missing",
                    variable,
                )),
            },
            Self::Abstraction { x, T, t } => {
                let existing_entry = gamma.insert(x.clone(), T.clone());
                if let Some(existing_type) = existing_entry {
                    return TypeError::derive(format!(
                        "expected variable `{}` to not be found in context, but was already present with type `{}`",
                        x, existing_type,
                    ));
                }

                let type_in = Box::new(T.clone());
                let type_out = Box::new(t.derive_type(gamma)?);
                Ok(Type::Function(type_in, type_out))
            },
            Self::Application { t1, t2 } => {
                let T1 = t1.derive_type(gamma.clone())?;
                let T2 = t2.derive_type(gamma.clone())?;

                let Type::Function(type_in, type_out) = T1 else {
                    return TypeError::derive(format!(
                        "expected term `{}` to be a function type but was `{}`",
                        t1, T1,
                    ));
                };

                if *type_in != T2 {
                    return TypeError::derive(format!(
                        "expected term `{}` to be of type `{}` but was `{}`",
                        t2, type_in, T2,
                    ));
                }

                Ok(*type_out)
            },
            Self::Sequence { t1, t2 } => {
                let T1 = t1.derive_type(gamma.clone())?;
                let T2 = t2.derive_type(gamma.clone())?;

                if T1 != Type::Unit {
                    return TypeError::derive(format!(
                        "expected term `{}` to be of type `{}` but was `{}`",
                        t1,
                        Type::Unit,
                        T1,
                    ));
                }

                Ok(T2)
            },
            Self::LetBinding { x, t1, t2 } => {
                let T1 = t1.derive_type(gamma.clone())?;

                let existing_entry = gamma.insert(x.clone(), T1.clone());
                if let Some(existing_type) = existing_entry {
                    return TypeError::derive(format!(
                        "expected variable `{}` to not be found in context, but was already present with type `{}`",
                        x, existing_type,
                    ));
                }

                let T2 = t2.derive_type(gamma.clone())?;
                Ok(T2)
            },
        }
    } // END derive_type

    /// assume bidirectional typing and infer the type of `self`
    fn infer_type(
        &self,
        gamma: HashMap<String, Type>,
    ) -> Result<Type, TypeError> {
        match self {
            Self::Variable(x) => match gamma.get(x) {
                Some(T) => Ok(T.clone()),
                None => TypeError::infer(format!(
                    "variable {} not found in context",
                    x,
                )),
            },
            Self::Abstraction { x: _, T: _, t: _ } => todo!(),
            Self::Application { t1, t2 } => {
                let T11T12 = t1.infer_type(gamma.clone())?;
                let Type::Function(T11, T12) = T11T12 else {
                    return TypeError::infer(format!(
                        "expected term {} to be a function type but was {}",
                        t1, T11T12,
                    ))
                };

                t2.check_type(*T11, gamma)?;
                Ok(*T12)
            },
            Self::Sequence { t1: _, t2: _ } => todo!(),
            Self::LetBinding { x: _, t1: _, t2: _ } => todo!(),
        }
    } // END infer_type

    /// assume bidirectional typing and check the type of `self`
    fn check_type(
        &self,
        expected: Type,
        gamma: HashMap<String, Type>,
    ) -> Result<(), TypeError> {
        match self {
            Self::Variable(x) => match gamma.get(x) {
                Some(T) => if *T == expected {
                    Ok(())
                } else {
                    TypeError::check(format!(
                        "expected variable {} to be of type {} but was {}",
                        x, expected, T,
                    ))
                },
                None => TypeError::check(format!(
                    "type of variable {} is unknown",
                    x
                )),
            },
            Self::Abstraction {x: _, T: _, t: _ } => todo!(),
            Self::Application { t1, t2 } => {
                let T11 = t2.derive_type(gamma.clone())?;
                let T12 = expected;
                t1.check_type(Type::fun(T11, T12), gamma)
            },
            Self::Sequence { t1: _, t2: _ } => todo!(),
            Self::LetBinding { x: _, t1: _, t2: _ } => todo!(),
        }
    } // END check_type
}

//==============================================================================
// tests
//==============================================================================
#[test]
fn should_derive_well_formed_terms_1() {
    let gamma = to_map([("x", Type::Unit)]);
    let term = Term::var("x");
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_derive_well_formed_terms_2() {
    let gamma = to_map([]);
    let term = Term::abs("x", Type::Unit, Term::var("x"));
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::identity_fun(Type::Unit));
}

#[test]
fn should_derive_well_formed_terms_3() {
    let gamma = to_map([("y", Type::Unit)]);
    let term = Term::app(
        Term::abs("x", Type::Unit, Term::var("x")),
        Term::var("y"),
    );
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_derive_well_formed_terms_4() {
    let gamma = to_map([
        ("x", Type::identity_fun(Type::Unit)),
        ("y", Type::Unit),
    ]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let derived = term.derive_type(gamma).unwrap();
    assert!(derived == Type::Unit);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_1() {
    let gamma = to_map([]);
    let term = Term::abs("x", Type::Unit, Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_2() {
    let gamma = to_map([("x", Type::Unit)]);
    let term = Term::abs("x", Type::Unit, Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_3() {
    let gamma = to_map([("x", Type::Unit), ("y", Type::Unit)]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

#[test]
fn should_return_error_when_deriving_malformed_terms_4() {
    let gamma = to_map([
        ("x",Type::identity_fun(Type::Unit)),
        ("y",Type::identity_fun(Type::Unit)),
    ]);
    let term = Term::app(Term::var("x"), Term::var("y"));
    let error = term.derive_type(gamma).unwrap_err();
    assert!(error.kind == TypeErrorKind::Derive);
}

//==============================================================================
// main
//==============================================================================
fn main() {
    // sequence extension
    eprintln!();
    eprintln!("sequence extension:");
    derive(
        [("x", Type::Unit), ("y", Type::Unit)],
        Term::seq(Term::var("x"), Term::var("y")),
    );
    derive(
        [
            ("x", Type::identity_fun(Type::Unit)),
            ("y", Type::Unit),
        ],
        Term::seq(Term::var("x"), Term::var("y")),
    );
    derive(
        [("y", Type::Unit)],
        Term::seq(
            Term::app(
                Term::abs("x", Type::Unit, Term::var("x")),
                Term::var("y"),
            ),
            Term::abs("x", Type::Unit, Term::var("x")),
        ),
    );

    // let bindings extension
    eprintln!();
    eprintln!("let bindings extension:");
    derive(
        [
            ("y", Type::identity_fun(Type::Unit)),
            ("z", Type::Unit),
        ],
        Term::letb(
            "x",
            Term::var("y"),
            Term::app(Term::var("x"), Term::var("z")),
        ),
    );

    // bidirectional typing
    eprintln!();
    eprintln!("bidirectional typing:");

    infer(
        [("x", Type::identity_fun(Type::Unit))],
        Term::var("x"),
    );
    check(
        [("x", Type::identity_fun(Type::Unit))],
        Term::var("x"),
        Type::identity_fun(Type::Unit),
    );

    infer(
        [],
        Term::var("x"),
    );
    check(
        [("x", Type::Unit)],
        Term::var("x"),
        Type::identity_fun(Type::Unit),
    );
}

//==============================================================================
// harnesses
//==============================================================================
fn derive<'a>(
    gamma: impl AsRef<[(&'a str, Type)]>,
    t: Term,
) {
    let gamma = to_map(gamma);
    let formatted_term = format_term(&gamma, &t);

    let T_string = match t.derive_type(gamma) {
        Ok(T) => format!("{}", T),
        Err(error) => format!("[ERROR {}]", error),
    };

    eprintln!(
        "{} : {}",
        formatted_term,
        T_string,
    );
}

fn infer<'a>(
    gamma: impl AsRef<[(&'a str, Type)]>,
    t: Term,
) {
    let gamma = to_map(gamma);
    let formatted_term = format_term(&gamma, &t);

    let T_string = match t.infer_type(gamma) {
        Ok(T) => format!("{}", T),
        Err(error) => format!("[ERROR {}]", error),
    };

    eprintln!(
        "{} => {}",
        formatted_term,
        T_string,
    );
}

fn check<'a>(
    gamma: impl AsRef<[(&'a str, Type)]>,
    t: Term,
    expected: Type,
) {
    let gamma = to_map(gamma);
    let formatted_term = format_term(&gamma, &t);

    eprintln!(
        "{} <= {}",
        formatted_term,
        expected,
    );

    match t.check_type(expected.clone(), gamma) {
        Ok(()) => eprintln!("ok"),
        Err(error) => eprintln!("ERROR {}", error)
    }
}

//==============================================================================
// util
//==============================================================================
fn to_map<'a>(gamma: impl AsRef<[(&'a str, Type)]>) -> HashMap<String, Type> {
    gamma.as_ref().into_iter()
        .map(|(x, T)| (x.to_string(), T.clone()))
        .collect::<HashMap<_,_>>()
}

fn format_term(
    gamma: &HashMap<String, Type>,
    t: &Term,
) -> String {
    let gamma_string = gamma
        .iter()
        .map(|(variable, variable_type)| format!("{} : {}", variable, variable_type))
        .collect::<Vec<_>>()
        .join(", ");

    let space = if gamma_string.is_empty() {
        ""
    } else {
        " "
    };

    format!(
        "{}{}⊢ {}",
        gamma_string, space, t
    )
}

