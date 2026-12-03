use std::collections::HashMap;

//==============================================================================
// definitions
//==============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
enum Type {
    Unit,
    Function(Box<Type>, Box<Type>),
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
    Synthesize,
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
            TypeErrorKind::Synthesize => "synthesis",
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

    fn new_derive<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Derive, message)
    }

    fn new_synthesize<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Synthesize, message)
    }

    fn new_check<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Check, message)
    }
}

//==============================================================================
// typechecker
//==============================================================================
impl Term {
    //--------------------------------------------------------------------------
    fn derive_type(
        &self,
        mut gamma: HashMap<String, Type>,
    ) -> Result<Type, TypeError> {
        match self {
            Self::Variable(variable) => match gamma.get(variable) {
                Some(variable_type) => Ok(variable_type.clone()),
                None => TypeError::new_derive(format!(
                    "expected variable `{}` to be found in context, but was missing",
                    variable,
                )),
            },
            Self::Abstraction { x, T, t } => {
                let existing_entry = gamma.insert(x.clone(), T.clone());
                if let Some(existing_type) = existing_entry {
                    return TypeError::new_derive(format!(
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
                    return TypeError::new_derive(format!(
                        "expected term `{}` to be a function type but was `{}`",
                        t1, T1,
                    ));
                };

                if *type_in != T2 {
                    return TypeError::new_derive(format!(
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
                    return TypeError::new_derive(format!(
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
                    return TypeError::new_derive(format!(
                        "expected variable `{}` to not be found in context, but was already present with type `{}`",
                        x, existing_type,
                    ));
                }

                let T2 = t2.derive_type(gamma.clone())?;
                Ok(T2)
            },
        }
    } // END derive_type

    //--------------------------------------------------------------------------
    fn synthesize_type(
        &self,
        mut gamma: HashMap<String, Type>,
    ) -> Result<Type, TypeError> {
        todo!();
    } // END synthesize_type

    //--------------------------------------------------------------------------
    fn check_type(
        &self,
        expected: Type,
        mut gamma: HashMap<String, Type>,
    ) -> Result<(), TypeError> {
        match self {
            Self::Variable(x) => match gamma.get(x) {
                Some(T) => *T == expected,
                None => false,
            },
            Self::Abstraction {x, T, t } => todo!(),
            Self::Application { t1, t2 } => todo!(),
            Self::Sequence { t1, t2 } => todo!(),
            Self::LetBinding { x, t1, t2 } => todo!(),
        };

        Ok(())
    } // END check_type
}

//==============================================================================
// main
//==============================================================================
fn main() {
    // well formed terms
    eprintln!();
    eprintln!("some well formed terms:");
    run_derive(
        [("x".to_string(), Type::Unit)].into(),
        Term::Variable("x".to_string()),
    );
    run_derive(
        [].into(),
        Term::Abstraction {
            x: "x".to_string(),
            T: Type::Unit,
            t: Box::new(Term::Variable("x".to_string())),
        },
    );
    run_derive(
        [("y".to_string(), Type::Unit)].into(),
        Term::Application {
            t1: Box::new(Term::Abstraction {
                x: "x".to_string(),
                T: Type::Unit,
                t: Box::new(Term::Variable("x".to_string())),
            }),
            t2: Box::new(Term::Variable("y".to_string())),
        },
    );
    run_derive(
        [
            (
                "x".to_string(),
                Type::Function(Box::new(Type::Unit), Box::new(Type::Unit)),
            ),
            ("y".to_string(), Type::Unit),
        ]
        .into(),
        Term::Application {
            t1: Box::new(Term::Variable("x".to_string())),
            t2: Box::new(Term::Variable("y".to_string())),
        },
    );

    // some malformed terms
    eprintln!();
    eprintln!("some malformed terms:");
    run_derive(
        [].into(),
        Term::Abstraction {
            x: "x".to_string(),
            T: Type::Unit,
            t: Box::new(Term::Variable("y".to_string())),
        },
    );
    run_derive(
        [("x".to_string(), Type::Unit)].into(),
        Term::Abstraction {
            x: "x".to_string(),
            T: Type::Unit,
            t: Box::new(Term::Variable("y".to_string())),
        },
    );
    run_derive(
        [("x".to_string(), Type::Unit), ("y".to_string(), Type::Unit)].into(),
        Term::Application {
            t1: Box::new(Term::Variable("x".to_string())),
            t2: Box::new(Term::Variable("y".to_string())),
        },
    );
    run_derive(
        [
            (
                "x".to_string(),
                Type::Function(Box::new(Type::Unit), Box::new(Type::Unit)),
            ),
            (
                "y".to_string(),
                Type::Function(Box::new(Type::Unit), Box::new(Type::Unit)),
            ),
        ]
        .into(),
        Term::Application {
            t1: Box::new(Term::Variable("x".to_string())),
            t2: Box::new(Term::Variable("y".to_string())),
        },
    );

    // sequence extension
    eprintln!();
    eprintln!("sequence extension:");
    run_derive(
        [("x".to_string(), Type::Unit), ("y".to_string(), Type::Unit)].into(),
        Term::Sequence {
            t1: Box::new(Term::Variable("x".to_string())),
            t2: Box::new(Term::Variable("y".to_string())),
        },
    );
    run_derive(
        [
            (
                "x".to_string(),
                Type::Function(Box::new(Type::Unit), Box::new(Type::Unit)),
            ),
            ("y".to_string(), Type::Unit),
        ]
        .into(),
        Term::Sequence {
            t1: Box::new(Term::Variable("x".to_string())),
            t2: Box::new(Term::Variable("y".to_string())),
        },
    );
    run_derive(
        [("y".to_string(), Type::Unit)].into(),
        Term::Sequence {
            t1: Box::new(Term::Application {
                t1: Box::new(Term::Abstraction {
                    x: "x".to_string(),
                    T: Type::Unit,
                    t: Box::new(Term::Variable("x".to_string())),
                }),
                t2: Box::new(Term::Variable("y".to_string())),
            }),
            t2: Box::new(Term::Abstraction {
                x: "x".to_string(),
                T: Type::Unit,
                t: Box::new(Term::Variable("x".to_string())),
            }),
        },
    );

    // let bindings extension
    eprintln!();
    eprintln!("let bindings extension:");
    run_derive(
        [
            (
                "y".to_string(),
                Type::Function(Box::new(Type::Unit), Box::new(Type::Unit)),
            ),
            ("z".to_string(), Type::Unit),
        ].into(),
        Term::LetBinding {
            x: "x".to_string(),
            t1: Box::new(Term::Variable("y".to_string())),
            t2: Box::new(Term::Application {
                t1: Box::new(Term::Variable("x".to_string())),
                t2: Box::new(Term::Variable("z".to_string())),
            }),
        },
    );
}

//==============================================================================
// derive harness
//==============================================================================
fn run_derive(
    gamma: HashMap<String, Type>,
    t: Term,
) {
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

//==============================================================================
// synthesize harness
//==============================================================================
fn run_synthesize(
    gamma: HashMap<String, Type>,
    t: Term,
) {
    let formatted_term = format_term(&gamma, &t);

    let T_string = match t.synthesize_type(gamma) {
        Ok(T) => format!("{}", T),
        Err(error) => format!("[ERROR {}]", error),
    };

    eprintln!(
        "{} => {}",
        formatted_term,
        T_string,
    );
}

//==============================================================================
// check harness
//==============================================================================
fn run_check(
    gamma: HashMap<String, Type>,
    t: Term,
    expected: Type,
) {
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
