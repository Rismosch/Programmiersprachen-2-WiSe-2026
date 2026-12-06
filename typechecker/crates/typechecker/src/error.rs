#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeErrorKind {
    Derive,
    Infer,
    Check,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeError {
    pub kind: TypeErrorKind,
    pub message: String,
}

impl std::fmt::Display for TypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let verb = match self.kind {
            TypeErrorKind::Derive => "derive",
            TypeErrorKind::Infer => "infer",
            TypeErrorKind::Check => "check",
        };

        write!(f, "failed to {} type: {}", verb, self.message)
    }
}

impl std::error::Error for TypeError {}

impl TypeError {
    pub fn new<T>(kind: TypeErrorKind, message: impl AsRef<str>) -> Result<T, Self> {
        Err(Self {
            kind,
            message: message.as_ref().to_string(),
        })
    }

    pub fn derive<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Derive, message)
    }

    pub fn infer<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Infer, message)
    }

    pub fn check<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Check, message)
    }
}
