#![allow(non_snake_case)]

use std::collections::HashMap;

use crate::Term;
use crate::Type;
use crate::TypeError;
use crate::util;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BidirectionalTyping;

impl BidirectionalTyping {
    /// assume bidirectional typing and infer the type of term
    pub fn infer(
        term: impl AsRef<Term>,
        mut gamma: HashMap<String, Type>,
    ) -> Result<Type, TypeError> {
        match term.as_ref() {
            Term::Unit => Ok(Type::Unit),
            Term::Variable(x) => match gamma.get(x) {
                Some(T) => Ok(T.clone()),
                None => TypeError::infer(format!("variable `{}` not found in context", x,)),
            },
            Term::Abstraction { x, T, t } => {
                let Some(T) = T else {
                    return TypeError::infer(format!(
                        "expected variable `{}` to have have an assigned type",
                        x,
                    ));
                };

                util::gamma_add(&mut gamma, x, T.clone(), TypeError::infer)?;
                let type_in = Box::new(T.clone());
                let type_out = Box::new(Self::infer(t, gamma)?);
                Ok(Type::Function(type_in, type_out))
            }
            Term::Application { t1, t2 } => {
                let inferred = Self::infer(t1, gamma.clone())?;
                let Type::Function(T11, T12) = inferred else {
                    return TypeError::infer(format!(
                        "expected term `{}` to be a function type but was `{}`",
                        t1, inferred,
                    ));
                };

                Self::check(t2, gamma, *T11)?;
                Ok(*T12)
            }
            Term::Sequence { t1, t2 } => {
                Self::check(t1, gamma.clone(), Type::Unit)?;
                Self::infer(t2, gamma)
            }
            Term::Ascription { t: _, T: _ } => todo!(),
            Term::LetBinding { x, t1, t2 } => {
                let T1 = Self::infer(t1, gamma.clone())?;
                util::gamma_add(&mut gamma, x, T1, TypeError::infer)?;
                Self::infer(t2, gamma)
            }
            Term::Pair { t1: _, t2: _ } => todo!(),
            Term::Tuple { ts: _ } => todo!(),
            Term::Projection { t: _, i: _ } => todo!(),
            Term::Reference { t: _ } => todo!(),
            Term::Dereference { t: _ } => todo!(),
            Term::Assignment { t1: _, t2: _ } => todo!(),
            Term::Location(_) => todo!(),
        }
    } // END infer

    /// assume bidirectional typing and check the type of self
    pub fn check(
        term: impl AsRef<Term>,
        mut gamma: HashMap<String, Type>,
        expected: Type,
    ) -> Result<(), TypeError> {
        match term.as_ref() {
            Term::Unit => {
                if expected == Type::Unit {
                    Ok(())
                } else {
                    TypeError::check(format!(
                        "expected `{}` to be of type `{}` but was `{}`",
                        term.as_ref(),
                        Type::Unit,
                        expected,
                    ))
                }
            }
            Term::Variable(x) => match gamma.get(x) {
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
            Term::Abstraction { x, T, t } => {
                let Type::Function(T1, T2) = expected.clone() else {
                    return TypeError::check(format!(
                        "expected the expected type to be a function type, but was `{}`",
                        expected,
                    ));
                };

                if let Some(T) = T
                    && *T != *T1
                {
                    return TypeError::check(format!(
                        "expected function argument to be untyped OR of type `{}`",
                        T1,
                    ));
                }

                util::gamma_add(&mut gamma, x, *T1, TypeError::infer)?;
                Self::check(t, gamma, *T2)
            }
            Term::Application { t1, t2 } => {
                let T11 = Self::infer(t2, gamma.clone())?;
                let T12 = expected;
                Self::check(t1, gamma, Type::fun(T11, T12))
            }
            Term::Sequence { t1, t2 } => {
                Self::check(t1, gamma.clone(), Type::Unit)?;
                Self::check(t2, gamma, expected)
            }
            Term::Ascription { t: _, T: _ } => todo!(),
            Term::LetBinding { x, t1, t2 } => {
                let T1 = Self::infer(t1, gamma.clone())?;
                util::gamma_add(&mut gamma, x, T1, TypeError::check)?;
                Self::check(t2, gamma, expected)
            }
            Term::Pair { t1: _, t2: _ } => todo!(),
            Term::Tuple { ts: _ } => todo!(),
            Term::Projection { t: _, i: _ } => todo!(),
            Term::Reference { t: _ } => todo!(),
            Term::Dereference { t: _ } => todo!(),
            Term::Assignment { t1: _, t2: _ } => todo!(),
            Term::Location(_) => todo!(),
        }
    } // END check
}
