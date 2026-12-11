#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeErrorKind {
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
            TypeErrorKind::Infer => "infer type",
            TypeErrorKind::Check => "check type",
        };

        write!(f, "failed to {}: {}", verb, self.message)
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

    pub fn infer<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Infer, message)
    }

    pub fn check<T>(message: impl AsRef<str>) -> Result<T, Self> {
        Self::new(TypeErrorKind::Check, message)
    }
}
