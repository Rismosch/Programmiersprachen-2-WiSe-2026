#![allow(non_snake_case)]

use std::collections::HashMap;

use crate::Term;
use crate::Type;
use crate::TypeError;
use crate::util;

impl Term {
    /// assume bidirectional typing and infer the type of `self`
    pub fn infer_type(&self, mut gamma: HashMap<String, Type>) -> Result<Type, TypeError> {
        match self {
            Self::Unit => Ok(Type::Unit),
            Self::Variable(x) => match gamma.get(x) {
                Some(T) => Ok(T.clone()),
                None => TypeError::infer(format!("variable `{}` not found in context", x,)),
            },
            Self::Abstraction { x, T, t } => {
                let Some(T) = T else {
                    return TypeError::infer(format!(
                        "expected variable `{}` to have have an assigned type",
                        x,
                    ));
                };

                util::gamma_add(&mut gamma, x, T.clone(), TypeError::infer)?;
                let type_in = Box::new(T.clone());
                let type_out = Box::new(t.infer_type(gamma)?);
                Ok(Type::Function(type_in, type_out))
            }
            Self::Application { t1, t2 } => {
                let inferred = t1.infer_type(gamma.clone())?;
                let Type::Function(T11, T12) = inferred else {
                    return TypeError::infer(format!(
                        "expected term `{}` to be a function type but was `{}`",
                        t1, inferred,
                    ));
                };

                t2.check_type(gamma, *T11)?;
                Ok(*T12)
            }
            Self::Sequence { t1, t2 } => {
                t1.check_type(gamma.clone(), Type::Unit)?;
                t2.infer_type(gamma)
            }
            Self::LetBinding { x, t1, t2 } => {
                let T1 = t1.infer_type(gamma.clone())?;
                util::gamma_add(&mut gamma, x, T1, TypeError::infer)?;
                t2.infer_type(gamma)
            }
        }
    } // END infer_type

    /// assume bidirectional typing and check the type of `self`
    pub fn check_type(
        &self,
        mut gamma: HashMap<String, Type>,
        expected: Type,
    ) -> Result<(), TypeError> {
        match self {
            Self::Unit => {
                if expected == Type::Unit {
                    Ok(())
                } else {
                    TypeError::check(format!(
                        "expected term `{}` to be of type `{}` but was `{}`",
                        self,
                        Type::Unit,
                        expected,
                    ))
                }
            }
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
            Self::Abstraction { x, T, t } => {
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
                t.check_type(gamma, *T2)
            }
            Self::Application { t1, t2 } => {
                let T11 = t2.infer_type(gamma.clone())?;
                let T12 = expected;
                t1.check_type(gamma, Type::fun(T11, T12))
            }
            Self::Sequence { t1, t2 } => {
                t1.check_type(gamma.clone(), Type::Unit)?;
                t2.check_type(gamma, expected)
            }
            Self::LetBinding { x, t1, t2 } => {
                let T1 = t1.infer_type(gamma.clone())?;
                util::gamma_add(&mut gamma, x, T1, TypeError::check)?;
                t2.check_type(gamma, expected)
            }
        }
    } // END check_type
}
