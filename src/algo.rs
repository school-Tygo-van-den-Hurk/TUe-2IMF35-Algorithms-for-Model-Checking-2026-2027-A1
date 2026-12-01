use ::std::hash::Hash;
use ::clap::ValueEnum;

/// Which algorithm to use when evaluating a `Formula` on a `StateMachine`,
#[derive(Default, Debug, ValueEnum, Clone, PartialEq, Eq, Hash)]
pub enum Algorithm {
    
    /// The naive implementation uses almost no optimization.
    #[default]
    Naive,

    /// A quicker algorithm developed by Emerson and Lei.
    EmersonLei,
}

impl std::fmt::Display for Algorithm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmersonLei => write!(f, "emerson-lei"),
            Self::Naive => write!(f, "naive"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eq() {
        assert_ne!(Algorithm::EmersonLei, Algorithm::Naive);
    }
}
