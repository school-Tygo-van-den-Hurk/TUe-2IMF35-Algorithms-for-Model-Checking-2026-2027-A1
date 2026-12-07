use ::core::result::Result;
use ::pest::error::Error;
use ::pest::iterators::Pair;
use ::pest::iterators::Pairs;
use ::std::fmt;

/// A mu-calculus formula.
#[derive(::pest_derive::Parser)]
#[grammar = "formulas.pest"]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Formula<'a> {
    
    /// A fix point identifier.
    FixedPoint {
        identifier: &'a str,
    },

    /// The constant `False`.
    False,
    
    /// The constant `true`.
    True,

    /// An and expression `&&`.
    And {
        right: Box<Formula<'a>>,
        left: Box<Formula<'a>>,
    },

    /// An or expression `||`.
    Or {
        right: Box<Formula<'a>>,
        left: Box<Formula<'a>>,
    },

    /// The diamond modality: `<action>formula`.
    Diamond {
        action: &'a str,
        inner: Box<Formula<'a>>,
    },

    /// The box modality: `[action]formula`. Called square because of rusts use of box.
    Square {
        action: &'a str,
        inner: Box<Formula<'a>>,
    },

    /// Mu fixed point formula.
    Mu {
        identifier: &'a str,
        inner: Box<Formula<'a>>,
    },
    
    /// Nu fixed point formula.
    Nu {
        identifier: &'a str,
        inner: Box<Formula<'a>>,
    },
}

impl<'a> Formula<'a> {

    /// Parse a string into a mu-formula.
    pub fn parse<'input>(input: &'input str) -> Result<Pairs<'input, Rule>, Error<Rule>> {
        <Self as ::pest::Parser<Rule>>::parse(Rule::main, input)
    }

    /// Creates a new formula from an input string.
    pub fn new(input: &'a str) -> Result<Self, Error<Rule>> {
        Self::try_from(input)
    }

    fn from_expr_rule(
        expression: Pair<'a, Rule>,
    ) -> Self {
        println!("{expression:?}");
        let rule = expression.as_rule();
        match rule {

            Rule::WHITESPACE => unreachable!(
                "concrete expression only, no whitespace"
            ),

            Rule::COMMENT => unreachable!(
                "concrete expression only, no comments"
            ),

            Rule::EOI => unreachable!(
                "concrete expression only, no end of input"
            ),

            Rule::main => unreachable!(
                "concrete expression only, no main expression"
            ),

            Rule::expression => unreachable!(
                "concrete expression only, not expression wrapper"
            ),
            
            Rule::action => unreachable!(
                "concrete expression only, actions on their own are not allowed"
            ),

            Rule::True => Self::True,
            Rule::False => Self::False,

            Rule::fixed_point => Self::FixedPoint { 
                identifier: expression.as_span().as_str()
            },

            Rule::and | Rule::or => {
                let mut inner = expression.into_inner();

                let left_expression = inner
                    .next()
                    .expect("no left expression")
                    .into_inner()
                    .next()
                    .expect("no expression in left side");

                let right_expression = inner
                    .next()
                    .expect("no right expression")
                    .into_inner()
                    .next()
                    .expect("no expression in right side");

                let left = Box::new(Self::from_expr_rule(left_expression));
                let right = Box::new(Self::from_expr_rule(right_expression));

                if rule == Rule::or {
                    Self::Or { right, left }
                } else {
                    Self::And { right, left }
                }
            },

            Rule::diamond | Rule::square => {                
                let inner = expression.into_inner();

                let action = inner
                    .find_first_tagged("action")
                    .expect("no action tag in expression")
                    .as_span()
                    .as_str();

                println!("ACTION: {action}");

                let inner_expression = inner
                    .find_first_tagged("expression")
                    .expect("no expression tag in expression")
                    .into_inner()
                    .next()
                    .expect("no expression in inner");

                println!("EXPRESSION: {inner_expression}");

                let formula = Self::from_expr_rule(inner_expression);
                let inner = Box::new(formula);
                
                if rule == Rule::diamond {
                    Self::Diamond { action, inner }
                } else {
                    Self::Square { action, inner }
                }
            },

            Rule::mu | Rule::nu => {
                let inner = expression.into_inner();

                let identifier = inner
                    .find_first_tagged("fixed_point")
                    .expect("no fixed point identifier in expression")
                    .as_span()
                    .as_str();
                
                let inner_expression = inner
                    .find_first_tagged("expression")
                    .expect("no expression tag in expression")
                    .into_inner()
                    .next()
                    .expect("no expression in inner");

                let formula = Self::from_expr_rule(inner_expression);
                let inner = Box::new(formula);

                if rule == Rule::mu {
                    Self::Mu { identifier, inner }
                } else {
                    Self::Nu { identifier, inner }
                }
            },
        }
    }
}

impl<'a> TryFrom<&'a str> for Formula<'a> {
    type Error = Error<Rule>;
    
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        let parsed = Self::parse(value)?;

        let main = parsed
            .into_iter()
            .next()
            .expect("no main pair in formula");

        let formula = main
            .into_inner()
            .find_first_tagged("expression")
            .expect("no expression tag in formula");

        assert_eq!(formula.as_rule(), Rule::expression, "formula is not an expression");

        let expression = formula
            .into_inner()
            .next()
            .expect("empty expression");

        Ok(Self::from_expr_rule(expression))
    }

}

impl<'a> fmt::Display for Formula<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", &match self {
            Formula::And { right, left } => format!("({left}&&{right})"),
            Formula::Or { right, left } => format!("({left}||{right})"),
            Formula::Diamond { action, inner } => format!("<{action}>{inner}"),
            Formula::Square { action, inner } => format!("[{action}]{inner}"),
            Formula::Mu { identifier, inner } => format!("mu {identifier}.{inner}"),
            Formula::Nu { identifier, inner } => format!("nu {identifier}.{inner}"),
            Formula::FixedPoint { identifier } => identifier.to_string(),
            Formula::False => "false".into(),
            Formula::True => "true".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_true() {
        let formula = "true";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::True));
    }

    #[test]
    fn test_new_true_misspelled() {
        let formula = "True";
        let result = Formula::try_from(formula);
        assert!(result.is_err(), "not valid formula parsed anyways")
    }

    #[test]
    fn test_new_false() {
        let formula = "false";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::False));
    }


    #[test]
    fn test_new_false_misspelled() {
        let formula = "False";
        let result = Formula::try_from(formula);
        assert!(result.is_err(), "not valid formula parsed anyways")
    }

    #[test]
    fn test_new_fix_point_identifier() {
        let formula = "X";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::FixedPoint {
            identifier: "X"
        }), "parsing did not return right match");
    }

    #[test]
    fn test_new_box_simple() {
        let formula = "[action]true";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::Square {
            action: "action", 
            inner: Box::new(Formula::True)
        }), "parsing did not return right match");
    }

    #[test]
    fn test_new_diamond_simple() {
        let formula = "<action>false";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::Diamond {
            action: "action", 
            inner: Box::new(Formula::False)
        }), "parsing did not return right match");
    }

    #[test]
    fn test_new_box_complex() {
        let formula = "[action1]<action2>true";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::Square {
            action: "action1", 
            inner: Box::new(Formula::Diamond { 
                action: "action2",
                inner: Box::new(Formula::True)
            }),
        }), "parsing did not return right match");
    }

    #[test]
    fn test_new_and_simple() {
        let formula = "(true&&false)";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::And {
            right: Box::new(Formula::False),
            left: Box::new(Formula::True),
        }), "parsing did not return right match");
    }

    #[test]
    fn test_new_or_simple() {
        let formula = "(true||false)";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::Or {
            right: Box::new(Formula::False),
            left: Box::new(Formula::True),
        }), "parsing did not return right match");
    }

    #[test]
    fn test_new_mu_simple() {
        let formula = "mu X.X";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::Mu {
            identifier: "X",
            inner: Box::new(Formula::FixedPoint { identifier: "X" }),
        }), "parsing did not return right match");
    }

    #[test]
    fn test_new_mu_complex() {
        let formula = "mu X.(<a>X||<b>true)";
        let result = Formula::try_from(formula);
        assert_eq!(result, Ok(Formula::Mu {
            identifier: "X",
            inner: Box::new(Formula::Or {
                right: Box::new(Formula::Diamond {
                    inner: Box::new(Formula::True),
                    action: "b",
                }),
                left: Box::new(Formula::Diamond {
                    inner: Box::new(Formula::FixedPoint { identifier: "X" }),
                    action: "a",
                }),
            }),
        }), "parsing did not return right match");
    }
}
