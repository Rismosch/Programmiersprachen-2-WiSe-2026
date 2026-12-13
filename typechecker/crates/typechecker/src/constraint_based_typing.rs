#![allow(non_snake_case)]

use std::collections::HashMap;
use std::collections::VecDeque;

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

/// entry at index `i` implies a substitution `?i -> Substitution[i]`
pub type Substitution = Vec<Type>;

//==============================================================================
// implementation
//==============================================================================

impl ConstraintBasedTyping {
    /// assume contraint based typing and infer the type of term
    pub fn infer(term: impl AsRef<Term>, gamma: HashMap<String, Type>) -> Result<Type, TypeError> {
        let mut solver = Self::default();
        let (T, C) = solver.get_constraints(term, gamma)?;

        //println!("{} constraints:", C.len());
        //for (lhs, rhs) in C.iter() {
        //    println!("- {} == {}", lhs, rhs);
        //}

        let substitution = Self::unify(C)?;

        let Type::UnificationVariable(i) = T else {
            return Ok(T);
        };

        Ok(substitution[i].clone())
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

                let (T, mut C) = self.get_constraints(t, gamma)?;

                // if the programmer gave us a variable type, add constraint
                if let Some(T) = variable_type {
                    C.push((i.clone(), T.clone()));
                }

                Ok((Type::fun(i.clone(), T), C))
            },
            Term::Application { t1, t2 } => {
                let i = self.fresh_unification_variable();

                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma.clone())?;

                let mut C = C1;
                C.append(&mut C2);
                C.push((T1, Type::fun(T2, i.clone())));

                Ok((i, C))
            },
            Term::Sequence { t1, t2 } => {
                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma.clone())?;

                let mut C = C1;
                C.append(&mut C2);
                C.push((T1, Type::Unit));

                Ok((T2, C))
            },
            Term::Ascription { t, T } => {
                let (T1, mut C) = self.get_constraints(t, gamma)?;

                C.push((T.clone(), T1));

                Ok((T.clone(), C))
            },
            Term::LetBinding { x, t1, t2 } => {
                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                util::gamma_add(&mut gamma, x, T1, TypeError::infer)?;
                let (T2, mut C2) = self.get_constraints(t2, gamma)?;

                let mut C = C1;
                C.append(&mut C2);

                Ok((T2, C))
            },
            Term::Pair { t1, t2 } => {
                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma.clone())?;

                let mut C = C1;
                C.append(&mut C2);

                Ok((Type::prod(T1, T2), C))
            },
            Term::PairProjection1 { t } => {
                let i = self.fresh_unification_variable();
                let j = self.fresh_unification_variable();

                let (T, mut C) = self.get_constraints(t, gamma)?;

                C.push((T, Type::prod(&i, &j)));

                Ok((i, C))
            },
            Term::PairProjection2 { t } => {
                let i = self.fresh_unification_variable();
                let j = self.fresh_unification_variable();

                let (T, mut C) = self.get_constraints(t, gamma)?;

                C.push((T, Type::prod(&i, &j)));

                Ok((j, C))
            },
            Term::Tuple { ts } => {
                let mut Ts = vec![];
                let mut C = vec![];

                for t in ts {
                    let (Ti, mut Ci) = self.get_constraints(t, gamma.clone())?;

                    Ts.push(Ti);
                    C.append(&mut Ci);
                }

                Ok((Type::tuple(Ts), C))
            },
            Term::TupleProjection { t, i } => {

                let (T, mut C) = self.get_constraints(t, gamma)?;

                let mut expected = vec![];
                for _ in 1..i+1 {
                    let var = self.fresh_unification_variable();
                    expected.push(var);
                }

                let Ti = expected[i-1].clone();

                C.push((T, Type::Tuple(expected)));

                Ok((Ti, C))
            },
        }
    } // END get_constraints

    pub fn unify(C: ConstraintCollection) -> Result<Substitution, TypeError> {
        let mut substitution = vec![];
        let mut C = VecDeque::from(C);

        while let Some(constraint) = C.pop_front() {
            let (i, T) = match constraint {
                (lhs, rhs) if lhs == rhs => continue,
                (Type::UnificationVariable(i), T) => (i, T),
                (T, Type::UnificationVariable(i)) => (i, T),
                (Type::Function(S1, S2), Type::Function(T1, T2)) => {
                    C.push_back((*S1, *T1));
                    C.push_back((*S2, *T2));
                    continue;
                },
                (Type::Product(S1, S2), Type::Product(T1, T2)) => {
                    C.push_back((*S1, *T1));
                    C.push_back((*S2, *T2));
                    continue;
                },
                (Type::Tuple(mut Ss), Type::Tuple(mut Ts)) => {
                    if Ts.len() < Ss.len() {
                        std::mem::swap(&mut Ss, &mut Ts);
                    }

                    for i in 0..Ss.len() {
                        let S = &Ss[i];
                        let T = &Ts[i];
                        C.push_back((S.clone(), T.clone()));
                    }

                    continue;
                }
                (lhs, rhs) => {
                    return TypeError::infer(format!("cant unify constraint `{} == {}`", lhs, rhs,));
                },
            };

            // resize substitution
            substitution.reserve(i);
            while i + 1 > substitution.len() {
                let s = Type::var(substitution.len());
                substitution.push(s);
            }

            // substitute
            substitution[i] = T.clone();

            let i = Type::var(i);
            for (lhs, rhs) in C.iter_mut() {
                Self::substitute(lhs, &i, &T);
                Self::substitute(rhs, &i, &T);
            }

            for s in substitution.iter_mut() {
                Self::substitute(s, &i, &T);
            }
        }

        Ok(substitution)
    } // END unify

    pub fn fresh_unification_variable(&mut self) -> Type {
        self.counter += 1;
        Type::var(self.counter)
    }

    pub fn substitute(T: &mut Type, from: &Type, to: &Type) {
        let vars = util::unification_variables_mut(T);
        for var in vars {
            if *var == *from {
                *var = to.clone();
            }
        }
    }
}
