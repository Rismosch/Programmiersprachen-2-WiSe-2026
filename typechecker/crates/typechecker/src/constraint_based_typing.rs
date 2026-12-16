#![allow(non_snake_case)]

use std::collections::HashMap;
use std::collections::VecDeque;

use crate::Term;
use crate::Type;
use crate::TypeError;
use crate::util;

pub const DEBUG_LOG: bool = false;

//==============================================================================
// definitions
//==============================================================================
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConstraintBasedTyping {
    counter: usize,
}

/// each entry implies the constraint `entry.0 == entry.1`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// implies `self.0 == self.1`
    Eq(Type, Type),
    /// implies `self.0` is of type tuple with minumum length of `self.1`
    IsTupleOfMinLen(Type, usize),
}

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

        if DEBUG_LOG {
            println!("{} constraints: ", C.len());
            for constraint in C.iter() {
                match constraint {
                    Constraint::Eq(lhs, rhs) => println!("- {} == {}", lhs, rhs),
                    Constraint::IsTupleOfMinLen(T, i) => {
                        println!("- {} is tuple of min len {}", T, i,)
                    }
                }
            }
        }

        let substitution = Self::unify(&C)?;

        if DEBUG_LOG {
            println!("substitution: ");
            for (i, s) in substitution.iter().enumerate() {
                println!("- ?{} -> {}", i, s);
            }
        }

        let mut S = T.clone();
        loop {
            let before = S.clone();

            for var in util::unification_variables_mut(&mut S) {
                let Type::UnificationVariable(i) = var else {
                    unreachable!();
                };

                if let Some(s) = substitution.get(*i) {
                    *var = s.clone();
                }
            }

            if S == before {
                break;
            }
        }

        Ok(S)
    } // END infer

    pub fn get_constraints(
        &mut self,
        term: impl AsRef<Term>,
        mut gamma: HashMap<String, Type>,
    ) -> Result<(Type, Vec<Constraint>), TypeError> {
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
                    C.push(Constraint::Eq(i.clone(), T.clone()));
                }

                Ok((Type::fun(i.clone(), T), C))
            }
            Term::Application { t1, t2 } => {
                let i = self.fresh_unification_variable();

                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma.clone())?;

                let mut C = C1;
                C.append(&mut C2);
                C.push(Constraint::Eq(T1, Type::fun(T2, i.clone())));

                Ok((i, C))
            }
            Term::Sequence { t1, t2 } => {
                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma.clone())?;

                let mut C = C1;
                C.append(&mut C2);
                C.push(Constraint::Eq(T1, Type::Unit));

                Ok((T2, C))
            }
            Term::Ascription { t, T } => {
                let (T1, mut C) = self.get_constraints(t, gamma)?;

                C.push(Constraint::Eq(T.clone(), T1));

                Ok((T.clone(), C))
            }
            Term::LetBinding { x, t1, t2 } => {
                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                util::gamma_add(&mut gamma, x, T1, TypeError::infer)?;
                let (T2, mut C2) = self.get_constraints(t2, gamma)?;

                let mut C = C1;
                C.append(&mut C2);

                Ok((T2, C))
            }
            Term::Pair { t1, t2 } => {
                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma.clone())?;

                let mut C = C1;
                C.append(&mut C2);

                Ok((Type::prod(T1, T2), C))
            }
            Term::Tuple(ts) => {
                let mut Ts = vec![];
                let mut C = vec![];

                for t in ts {
                    let (Ti, mut Ci) = self.get_constraints(t, gamma.clone())?;

                    Ts.push(Ti);
                    C.append(&mut Ci);
                }

                Ok((Type::tuple(Ts), C))
            }
            Term::Projection { t, i } => {
                let (T, mut C) = self.get_constraints(t, gamma)?;

                let mut expected = vec![];
                for _ in 0..*i {
                    let var = self.fresh_unification_variable();
                    expected.push(var);
                }

                if *i == 0 {
                    return TypeError::infer("0 is not a valid projection");
                }

                let Ti = expected[i - 1].clone();

                C.push(Constraint::Eq(T.clone(), Type::Tuple(expected)));
                C.push(Constraint::IsTupleOfMinLen(T, *i));

                Ok((Ti, C))
            }
            Term::Reference(t) => {
                let (T, C) = self.get_constraints(t, gamma)?;

                Ok((Type::reference(T), C))
            }
            Term::Dereference(t) => {
                let i = self.fresh_unification_variable();
                let (T, mut C) = self.get_constraints(t, gamma)?;

                C.push(Constraint::Eq(T, Type::reference(&i)));
                Ok((i, C))
            }
            Term::Assignment { t1, t2 } => {
                let i = self.fresh_unification_variable();

                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma)?;

                let mut C = C1;
                C.append(&mut C2);

                C.push(Constraint::Eq(T1, Type::reference(&i)));
                C.push(Constraint::Eq(T2, i));

                Ok((Type::Unit, C))
            }
            Term::Location(_) => {
                let i = self.fresh_unification_variable();
                Ok((Type::reference(i), vec![]))
            }
            Term::Number(_) => Ok((Type::Nat, vec![])),
            Term::Boolean(_) => Ok((Type::Bool, vec![])),
            Term::Succ(t) => {
                let (T, mut C) = self.get_constraints(t, gamma)?;
                C.push(Constraint::Eq(T, Type::Nat));
                Ok((Type::Nat, C))
            }
            Term::Pred(t) => {
                let (T, mut C) = self.get_constraints(t, gamma)?;
                C.push(Constraint::Eq(T, Type::Nat));
                Ok((Type::Nat, C))
            }
            Term::IsZero(t) => {
                let (T, mut C) = self.get_constraints(t, gamma)?;
                C.push(Constraint::Eq(T, Type::Nat));
                Ok((Type::Bool, C))
            }
            Term::IfThenElse { t1, t2, t3 } => {
                let (T1, C1) = self.get_constraints(t1, gamma.clone())?;
                let (T2, mut C2) = self.get_constraints(t2, gamma.clone())?;
                let (T3, mut C3) = self.get_constraints(t3, gamma)?;

                let mut C = C1;
                C.append(&mut C2);
                C.append(&mut C3);
                C.push(Constraint::Eq(T1, Type::Bool));
                C.push(Constraint::Eq(T2.clone(), T3));

                Ok((T2, C))
            }
        }
    } // END get_constraints

    pub fn unify(C: &[Constraint]) -> Result<Substitution, TypeError> {
        let mut substitution = vec![];
        let mut C = VecDeque::from(C.to_vec());

        while let Some(constraint) = C.pop_front() {
            let (i, T) = match constraint {
                Constraint::Eq(lhs, rhs) if lhs == rhs => continue,
                Constraint::Eq(Type::UnificationVariable(i), T) => (i, T),
                Constraint::Eq(T, Type::UnificationVariable(i)) => (i, T),
                Constraint::Eq(Type::Ref(T1), Type::Ref(T2)) => {
                    C.push_back(Constraint::Eq(*T1, *T2));
                    continue;
                }
                Constraint::Eq(Type::Function(S1, S2), Type::Function(T1, T2)) => {
                    C.push_back(Constraint::Eq(*S1, *T1));
                    C.push_back(Constraint::Eq(*S2, *T2));
                    continue;
                }
                Constraint::Eq(lhs, rhs) if lhs.is_tuple() && rhs.is_tuple() => {
                    let Type::Tuple(mut Ss) = lhs.as_tuple() else {
                        unreachable!();
                    };

                    let Type::Tuple(mut Ts) = rhs.as_tuple() else {
                        unreachable!();
                    };

                    if Ts.len() < Ss.len() {
                        std::mem::swap(&mut Ss, &mut Ts);
                    }

                    for i in 0..Ss.len() {
                        let S = &Ss[i];
                        let T = &Ts[i];
                        C.push_back(Constraint::Eq(S.clone(), T.clone()));
                    }

                    continue;
                }
                Constraint::IsTupleOfMinLen(T, len) => {
                    let T = T.as_tuple();
                    let Type::Tuple(ref Ts) = T else {
                        return TypeError::infer(format!("expected type `{}` to be a tuple", T,));
                    };

                    if Ts.len() < len {
                        return TypeError::infer(format!(
                            "expected `{}` to have a minimum length of {} but was {}",
                            T,
                            len,
                            Ts.len(),
                        ));
                    }

                    continue;
                }
                Constraint::Eq(lhs, rhs) => {
                    return TypeError::infer(format!(
                        "cannot unify constraint `{} == {}`",
                        lhs, rhs,
                    ));
                }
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
            for constraint in C.iter_mut() {
                match constraint {
                    Constraint::Eq(lhs, rhs) => {
                        Self::substitute(lhs, &i, &T);
                        Self::substitute(rhs, &i, &T);
                    }
                    Constraint::IsTupleOfMinLen(TTuple, _len) => {
                        Self::substitute(TTuple, &i, &T);
                    }
                }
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
