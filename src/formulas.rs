use ::core::result::Result;
use ::pest::error::Error;
use ::pest::iterators::Pairs;

#[derive(::pest_derive::Parser)]
#[grammar = "formulas.pest"]
pub struct Parser;

impl Parser {

    /// Parse a string into a mu-formula.
    #[allow(unused, dead_code)]
    pub fn parse<'input>(input: &'input str) -> Result<Pairs<'input, Rule>, Error<Rule>> {
        <Self as ::pest::Parser<Rule>>::parse(Rule::main, input)
    }
}
