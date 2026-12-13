#![allow(non_snake_case)]

//==============================================================================
// definitions
//==============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Unit,
    Function(Box<Type>, Box<Type>),
    Product(Box<Type>, Box<Type>),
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
    Projection1 {
        t: Box<Term>
    },
    Projection2 {
        t: Box<Term>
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

    pub fn asc(t: Term, T: Type) -> Self {
        Self::Ascription {
            t: Box::new(t),
            T: T,
        }
    }

    pub fn letb(x: impl AsRef<str>, t1: Term, t2: Term) -> Self {
        Self::LetBinding {
            x: x.as_ref().to_string(),
            t1: Box::new(t1),
            t2: Box::new(t2),
        }
    }

    pub fn pair(t1: Term, t2: Term) -> Self {
        Self::Pair {
            t1: Box::new(t1),
            t2: Box::new(t2),
        }
    }

    pub fn proj1(t: Term) -> Self {
        Self::Projection1 {
            t: Box::new(t),
        }
    }

    pub fn proj2(t: Term) -> Self {
        Self::Projection2 {
            t: Box::new(t),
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
            Self::Projection1 { t } => write!(f, "{}.1", t),
            Self::Projection2 { t } => write!(f, "{}.2", t),
        }
    }
}
