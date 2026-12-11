#![allow(non_snake_case)]

use std::collections::HashMap;

use crate::Term;
use crate::Type;
use crate::TypeError;
use crate::util;

//==============================================================================
// definitions
//==============================================================================
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstraintBasedTyping {
    counter: usize,
}

/// each entry implies the constraint `entry.0 == entry.1`
pub type ConstraintCollection = Vec<(Type, Type)>;

//==============================================================================
// implementation
//==============================================================================

impl ConstraintBasedTyping {
    /// assume contraint based typing and infer the type of term
    pub fn infer(term: impl AsRef<Term>, gamma: HashMap<String, Type>) -> Result<Type, TypeError> {
        let mut solver = Self::default();
        let (T, C) = solver.get_constraints(term, gamma)?;

        println!("{} constraints:", C.len());
        for (T1, T2) in C.iter() {
            println!("- {} = {}", T1, T2);
        }

        Ok(T)
    } // END infer

    pub fn get_constraints(
        &mut self,
        term: impl AsRef<Term>,
        mut gamma: HashMap<String, Type>,
    ) -> Result<(Type, ConstraintCollection), TypeError> {
        match term.as_ref() {
            Term::Unit => Ok((Type::Unit, vec![])),
            Term::Variable(x) => match gamma.get(x) {
                Some(T) => Ok((T.clone(), vec![])),
                None => TypeError::infer(format!("variable `{}` not found in context", x,)),
            },
            Term::Abstraction {
                x,
                T: variable_type,
                t,
            } => {
                let i = self.fresh_unification_variable();
                util::gamma_add(&mut gamma, x, i.clone(), TypeError::infer)?;

                let (T, mut C) = Self::get_constraints(self, t, gamma)?;

                // if the programmer gave us a variable type, add constraint
                if let Some(T) = variable_type {
                    C.push((i.clone(), T.clone()));
                }

                Ok((Type::fun(i.clone(), T), C))
            }
            Term::Application { t1, t2 } => {
                let i = self.fresh_unification_variable();

                let (T1, C1) = Self::get_constraints(self, t1, gamma.clone())?;
                let (T2, mut C2) = Self::get_constraints(self, t2, gamma.clone())?;

                let mut C = C1;
                C.append(&mut C2);
                C.push((T1, Type::fun(T2, i.clone())));

                Ok((i, C))
            }
            Term::Sequence { t1, t2 } => todo!(),
            Term::LetBinding { x, t1, t2 } => todo!(),
        }
    } // END get_constraints

    pub fn fresh_unification_variable(&mut self) -> Type {
        self.counter += 1;
        Type::UnificationVariable(self.counter)
    }
}
