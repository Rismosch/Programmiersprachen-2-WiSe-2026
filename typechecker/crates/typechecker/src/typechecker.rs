#![allow(non_snake_case)]

use std::collections::HashMap;

use crate::TypeError;

//==============================================================================
// definitions
//==============================================================================
static mut PLACEHOLDER_COUNTER: usize = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Unit,
    Function(Box<Type>, Box<Type>),
    Placeholder(usize),
}

impl Type {
    pub fn fun(T1: Type, T2: Type) -> Self {
        Self::Function(Box::new(T1), Box::new(T2))
    }

    pub fn identity_fun(T: Type) -> Self {
        Self::fun(T.clone(), T)
    }

    pub fn placeholder() -> Self {
        let id = unsafe {
            PLACEHOLDER_COUNTER += 1;
            PLACEHOLDER_COUNTER
        };

        Self::Placeholder(id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    Variable(String),
    Abstraction {
        x: String,
        T: Option<Type>,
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

    pub fn abs(x: impl AsRef<str>, T: Option<Type>, t: Term) -> Self {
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
            Self::Placeholder(id) => write!(f, "?{}", id),
        }
    }
}

impl std::fmt::Display for Term {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Variable(x) => write!(f, "{}", x),
            Self::Abstraction { x, T: Some(T), t } => write!(f, "(λ{} : {}.{})", x, T, t),
            Self::Abstraction { x, T: None, t } => write!(f, "(λ{}.{})", x, t),
            Self::Application { t1, t2 } => write!(f, "({} {})", t1, t2),
            Self::Sequence { t1, t2 } => write!(f, "({}; {})", t1, t2),
            Self::LetBinding { x, t1, t2 } => write!(f, "let {}={} in {}", x, t1, t2),
        }
    }
}

//==============================================================================
// implementation
//==============================================================================
impl Term {
    /// assume `self` to be well typed and derive its type
    pub fn derive_type(&self, mut gamma: HashMap<String, Type>) -> Result<Type, TypeError> {
        match self {
            Self::Variable(variable) => match gamma.get(variable) {
                Some(variable_type) => Ok(variable_type.clone()),
                None => TypeError::derive(format!(
                    "expected variable `{}` to be found in context, but was missing",
                    variable,
                )),
            },
            Self::Abstraction { x, T, t } => {
                let Some(T) = T else {
                    return TypeError::derive(format!(
                        "expected variable `{}` to have have an assigned type",
                        x,
                    ));
                };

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
            }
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
            }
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
            }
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
            }
        }
    } // END derive_type

    /// assume bidirectional typing and infer the type of `self`
    pub fn infer_type(&self, gamma: HashMap<String, Type>) -> Result<Type, TypeError> {
        match self {
            Self::Variable(x) => match gamma.get(x) {
                Some(T) => Ok(T.clone()),
                None => TypeError::infer(format!("variable `{}` not found in context", x,)),
            },
            Self::Abstraction { x, T, t } => todo!(),
            Self::Application { t1, t2 } => {
                let T11T12 = t1.infer_type(gamma.clone())?;
                let Type::Function(T11, T12) = T11T12 else {
                    return TypeError::infer(format!(
                        "expected term `{}` to be a function type but was `{}`",
                        t1, T11T12,
                    ));
                };

                t2.check_type(*T11, gamma)?;
                Ok(*T12)
            }
            Self::Sequence { t1, t2 } => {
                t1.check_type(Type::Unit, gamma.clone())?;
                t2.infer_type(gamma)
            }
            Self::LetBinding { x, t1, t2 } => todo!(),
        }
    } // END infer_type

    /// assume bidirectional typing and check the type of `self`
    pub fn check_type(
        &self,
        expected: Type,
        gamma: HashMap<String, Type>,
    ) -> Result<(), TypeError> {
        match self {
            Self::Variable(x) => match gamma.get(x) {
                Some(T) => {
                    if *T == expected {
                        Ok(())
                    } else {
                        TypeError::check(format!(
                            "expected variable `{}` to be of type `{}` but was `{}`",
                            x, expected, T,
                        ))
                    }
                }
                None => TypeError::check(format!("type of variable `{}` is unknown", x)),
            },
            Self::Abstraction { x, T, t } => todo!(),
            Self::Application { t1, t2 } => {
                let T11 = t2.derive_type(gamma.clone())?;
                let T12 = expected;
                t1.check_type(Type::fun(T11, T12), gamma)
            }
            Self::Sequence { t1, t2 } => {
                t1.check_type(Type::Unit, gamma.clone())?;
                t2.check_type(expected, gamma)
            }
            Self::LetBinding { x, t1, t2 } => todo!(),
        }
    } // END check_type
}
