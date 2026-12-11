#![allow(non_snake_case)]

use std::collections::HashMap;

use crate::Term;
use crate::Type;
use crate::TypeError;
use crate::util;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstraintBasedTyping;

impl ConstraintBasedTyping {
    /// assume contraint based typing and infer the type of `self`
    pub fn infer(
        term: impl AsRef<Term>,
        mut gamma: HashMap<String, Type>,
    ) -> Result<Type, TypeError> {
        match term.as_ref() {
            Term::Unit => Ok(Type::Unit),
            Term::Variable(x) => todo!(),
            Term::Abstraction { x, T, t } => todo!(),
            Term::Application { t1, t2 } => todo!(),
            Term::Sequence { t1, t2 } => todo!(),
            Term::LetBinding { x, t1, t2 } => todo!(),
        }
    } // END infer_type_constraint_based
}
