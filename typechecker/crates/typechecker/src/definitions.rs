#![allow(non_snake_case)]

//==============================================================================
// definitions
//==============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Unit,
    Nat,
    Bool,
    Function(Box<Type>, Box<Type>),
    Product(Box<Type>, Box<Type>),
    Tuple(Vec<Type>),
    Ref(Box<Type>),
    UnificationVariable(usize),
}

impl Type {
    pub fn fun(T1: impl AsRef<Type>, T2: impl AsRef<Type>) -> Self {
        Self::Function(Box::new(T1.as_ref().clone()), Box::new(T2.as_ref().clone()))
    }

    pub fn funi(T: impl AsRef<Type>) -> Self {
        let T = T.as_ref();
        Self::fun(T, T)
    }

    pub fn prod(T1: impl AsRef<Type>, T2: impl AsRef<Type>) -> Self {
        Self::Product(Box::new(T1.as_ref().clone()), Box::new(T2.as_ref().clone()))
    }

    pub fn tuple(slice: impl AsRef<[Type]>) -> Self {
        Self::Tuple(slice.as_ref().to_vec())
    }

    pub fn reference(T: impl AsRef<Type>) -> Self {
        Self::Ref(Box::new(T.as_ref().clone()))
    }

    pub fn var(i: usize) -> Self {
        Self::UnificationVariable(i)
    }

    pub fn is_tuple(&self) -> bool {
        match self {
            Self::Unit => false,
            Self::Nat => false,
            Self::Bool => false,
            Self::Function(_, _) => false,
            Self::Product(_, _) => true,
            Self::Tuple(_) => true,
            Self::Ref(_) => false,
            Self::UnificationVariable(_) => false,
        }
    }

    pub fn as_tuple(&self) -> Self {
        match self {
            Self::Unit => self.clone(),
            Self::Nat => self.clone(),
            Self::Bool => self.clone(),
            Self::Function(_, _) => self.clone(),
            Self::Product(lhs, rhs) => Self::tuple([*lhs.clone(), *rhs.clone()]),
            Self::Tuple(_) => self.clone(),
            Self::Ref(_) => self.clone(),
            Self::UnificationVariable(_) => self.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    // STLC
    Unit,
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

    // extensions
    Sequence {
        t1: Box<Term>,
        t2: Box<Term>,
    },
    Ascription {
        t: Box<Term>,
        T: Type,
    },
    LetBinding {
        x: String,
        t1: Box<Term>,
        t2: Box<Term>,
    },
    Pair {
        t1: Box<Term>,
        t2: Box<Term>,
    },
    Tuple(Vec<Term>),
    Projection {
        t: Box<Term>,
        i: usize,
    },

    // references
    Reference(Box<Term>),
    Dereference(Box<Term>),
    Assignment {
        t1: Box<Term>,
        t2: Box<Term>,
    },
    Location(usize),

    // nat and bool
    Number(isize),
    Boolean(bool),
    Succ(Box<Term>),
    Pred(Box<Term>),
    IsZero(Box<Term>),
    IfThenElse {
        t1: Box<Term>,
        t2: Box<Term>,
        t3: Box<Term>,
    },
}

impl Term {
    pub fn var(x: impl AsRef<str>) -> Self {
        Self::Variable(x.as_ref().to_string())
    }

    pub fn abs(x: impl AsRef<str>, T: Option<Type>, t: impl AsRef<Term>) -> Self {
        Self::Abstraction {
            x: x.as_ref().to_string(),
            T,
            t: Box::new(t.as_ref().clone()),
        }
    }

    pub fn app(t1: impl AsRef<Term>, t2: impl AsRef<Term>) -> Self {
        Self::Application {
            t1: Box::new(t1.as_ref().clone()),
            t2: Box::new(t2.as_ref().clone()),
        }
    }

    pub fn seq(ts: &[Term]) -> Self {
        assert!(ts.len() > 0);

        let mut t = ts[0].clone();
        for next in ts.iter().skip(1) {
            t = Self::Sequence {
                t1: Box::new(t),
                t2: Box::new(next.clone()),
            }
        }

        t
    }

    pub fn asc(t: impl AsRef<Term>, T: impl AsRef<Type>) -> Self {
        Self::Ascription {
            t: Box::new(t.as_ref().clone()),
            T: T.as_ref().clone(),
        }
    }

    pub fn letb(x: impl AsRef<str>, t1: impl AsRef<Term>, t2: impl AsRef<Term>) -> Self {
        Self::LetBinding {
            x: x.as_ref().to_string(),
            t1: Box::new(t1.as_ref().clone()),
            t2: Box::new(t2.as_ref().clone()),
        }
    }

    pub fn pair(t1: impl AsRef<Term>, t2: impl AsRef<Term>) -> Self {
        Self::Pair {
            t1: Box::new(t1.as_ref().clone()),
            t2: Box::new(t2.as_ref().clone()),
        }
    }

    pub fn tuple(ts: impl IntoIterator<Item = Term>) -> Self {
        Self::Tuple(ts.into_iter().collect())
    }

    pub fn proj(t: impl AsRef<Term>, i: usize) -> Self {
        Self::Projection {
            t: Box::new(t.as_ref().clone()),
            i,
        }
    }

    pub fn reference(t: impl AsRef<Term>) -> Self {
        Self::Reference(Box::new(t.as_ref().clone()))
    }

    pub fn deref(t: impl AsRef<Term>) -> Self {
        Self::Dereference(Box::new(t.as_ref().clone()))
    }

    pub fn assign(t1: impl AsRef<Term>, t2: impl AsRef<Term>) -> Self {
        Self::Assignment {
            t1: Box::new(t1.as_ref().clone()),
            t2: Box::new(t2.as_ref().clone()),
        }
    }

    pub fn loc(id: usize) -> Self {
        Self::Location(id)
    }

    pub fn succ(t: impl AsRef<Term>) -> Self {
        Self::Succ(Box::new(t.as_ref().clone()))
    }

    pub fn pred(t: impl AsRef<Term>) -> Self {
        Self::Pred(Box::new(t.as_ref().clone()))
    }

    pub fn is_zero(t: impl AsRef<Term>) -> Self {
        Self::IsZero(Box::new(t.as_ref().clone()))
    }

    pub fn if_then_else(t1: impl AsRef<Term>, t2: impl AsRef<Term>, t3: impl AsRef<Term>) -> Self {
        Self::IfThenElse {
            t1: Box::new(t1.as_ref().clone()),
            t2: Box::new(t2.as_ref().clone()),
            t3: Box::new(t3.as_ref().clone()),
        }
    }
}

//==============================================================================
// trait impls
//==============================================================================

impl AsRef<Type> for Type {
    fn as_ref(&self) -> &Type {
        self
    }
}

impl AsRef<Term> for Term {
    fn as_ref(&self) -> &Term {
        self
    }
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unit => write!(f, "Unit"),
            Self::Nat => write!(f, "Nat"),
            Self::Bool => write!(f, "Bool"),
            Self::Function(T1, T2) => {
                write!(f, "({} -> {})", T1, T2)
            }
            Self::Product(T1, T2) => write!(f, "({} x {})", T1, T2),
            Self::Tuple(Ts) => {
                let type_string = Ts
                    .iter()
                    .map(|T| T.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{{{}}}", type_string)
            }
            Self::Ref(T) => write!(f, "Ref {}", T),
            Self::UnificationVariable(i) => write!(f, "?{}", i),
        }
    }
}

impl std::fmt::Display for Term {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unit => write!(f, "unit"),
            Self::Variable(x) => write!(f, "{}", x),
            Self::Abstraction { x, T, t } => {
                let type_string = match T {
                    Some(T) => format!(" : {}", T),
                    None => String::new(),
                };
                write!(f, "(λ{}{}. {})", x, type_string, t)
            }
            Self::Application { t1, t2 } => write!(f, "({} {})", t1, t2),
            Self::Sequence { t1, t2 } => write!(f, "({}; {})", t1, t2),
            Self::Ascription { t, T } => write!(f, "({} as {})", t, T),
            Self::LetBinding { x, t1, t2 } => write!(f, "(let {} = {} in {})", x, t1, t2),
            Self::Pair { t1, t2 } => write!(f, "{{{}, {}}}", t1, t2),
            Self::Tuple(ts) => {
                let term_string = ts
                    .iter()
                    .map(|T| T.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{{{}}}", term_string)
            }
            Self::Projection { t, i } => write!(f, "{}.{}", t, i),
            Self::Reference(t) => write!(f, "ref({})", t),
            Self::Dereference(t) => write!(f, "!{}", t),
            Self::Assignment { t1, t2 } => write!(f, "({} := {})", t1, t2),
            Self::Location(id) => write!(f, "l{}", id),
            Self::Number(n) => write!(f, "{}", n),
            Self::Boolean(b) => write!(f, "{}", b),
            Self::Succ(t) => write!(f, "succ({})", t),
            Self::Pred(t) => write!(f, "pred({})", t),
            Self::IsZero(t) => write!(f, "is_zero({})", t),
            Self::IfThenElse { t1, t2, t3 } => {
                write!(f, "(if {} then {} else {})", t1, t2, t3)
            }
        }
    }
}
