#![allow(non_snake_case)]

//==============================================================================
// definitions
//==============================================================================
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Unit,
    Function(Box<Type>, Box<Type>),
    UnificationVariable(usize),
}

impl Type {
    pub fn fun(T1: Type, T2: Type) -> Self {
        Self::Function(Box::new(T1), Box::new(T2))
    }

    pub fn funi(T: Type) -> Self {
        Self::fun(T.clone(), T)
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
            Self::Function(lhs, rhs) => {
                write!(f, "({} -> {})", lhs, rhs)
            }
            Self::UnificationVariable(id) => write!(f, "?{}", id),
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
            Self::LetBinding { x, t1, t2 } => write!(f, "let {}={} in {}", x, t1, t2),
        }
    }
}
