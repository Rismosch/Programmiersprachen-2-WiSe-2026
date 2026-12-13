#![allow(non_snake_case)]

//==============================================================================
// definitions
//==============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Unit,
    Function(Box<Type>, Box<Type>),
    Product(Box<Type>, Box<Type>),
    Tuple(Vec<Type>),
    UnificationVariable(usize),
}

impl Type {
    pub fn fun(T1: impl AsRef<Type>, T2: impl AsRef<Type>) -> Self {
        Self::Function(
            Box::new(T1.as_ref().clone()),
            Box::new(T2.as_ref().clone()),
        )
    }

    pub fn funi(T: impl AsRef<Type>) -> Self {
        let T = T.as_ref();
        Self::fun(T, T)
    }

    pub fn prod(T1: impl AsRef<Type>, T2: impl AsRef<Type>) -> Self {
        Self::Product(
            Box::new(T1.as_ref().clone()),
            Box::new(T2.as_ref().clone()),
        )
    }

    pub fn tuple(slice: impl AsRef<[Type]>) -> Self {
        Self::Tuple(slice.as_ref().to_vec())
    }

    pub fn var(i: usize) -> Self {
        Self::UnificationVariable(i)
    }

    pub fn is_tuple(&self) -> bool {
        match self {
            Self::Unit => false,
            Self::Function(_, _) => false,
            Self::Product(_, _) => true,
            Self::Tuple(_) => true,
            Self::UnificationVariable(_) => false,
        }
    }

    pub fn as_tuple(&self) -> Self {
        match self {
            Self::Unit => self.clone(),
            Self::Function(_, _) => self.clone(),
            Self::Product(lhs, rhs) => Self::tuple([*lhs.clone(), *rhs.clone()]),
            Self::Tuple(_) => self.clone(),
            Self::UnificationVariable(_) => self.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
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
    Tuple {
        ts: Vec<Term>,
    },
    Projection {
        t: Box<Term>,
        i: usize,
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

    pub fn seq(t1: impl AsRef<Term>, t2: impl AsRef<Term>) -> Self {
        Self::Sequence {
            t1: Box::new(t1.as_ref().clone()),
            t2: Box::new(t2.as_ref().clone()),
        }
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

    pub fn tuple(ts: impl IntoIterator<Item=Term>) -> Self {
        Self::Tuple {
            ts: ts.into_iter().collect(),
        }
    }

    pub fn proj(t: impl AsRef<Term>, i: usize) -> Self {
        Self::Projection {
            t: Box::new(t.as_ref().clone()),
            i,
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
            Self::Function(T1, T2) => {
                write!(f, "({} -> {})", T1, T2)
            },
            Self::Product(T1, T2) => write!(f, "({} x {})", T1, T2),
            Self::UnificationVariable(i) => write!(f, "?{}", i),
            Self::Tuple(Ts) => {
                let type_string = Ts.iter()
                    .map(|T| T.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{{{}}}", type_string)
            },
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
            Self::Ascription { t, T } => write!(f, "{} as {}", t, T),
            Self::LetBinding { x, t1, t2 } => write!(f, "let {} = {} in {}", x, t1, t2),
            Self::Pair { t1, t2 } => write!(f, "{{{}, {}}}", t1, t2),
            Self::Tuple { ts } => {
                let term_string = ts.iter()
                    .map(|T| T.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{{{}}}", term_string)
            },
            Self::Projection { t, i } => write!(f, "{}.{}", t, i),
        }
    }
}
