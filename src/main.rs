//! Main CLI for this assignment.

use ::clap::Parser;
use ::clap::Subcommand;
use ::clap::ValueEnum;
use ::std::path::PathBuf;
use ::tue_2imf35_a1::formulas::Formula;
use ::tue_2imf35_a1::states::StateMachine;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Grammar {
    Formula,
    StateMachine,
}

#[derive(Debug, Clone, Subcommand)]
enum Command {
    /// Parse an input against a grammar.
    Parse {
        /// Grammar to use.
        #[arg(value_enum)]
        grammar: Grammar,

        /// Input to parse.
        input: String,
    },

    /// Check formulas against a state machine.
    Check {
        /// Formula files to check.
        #[arg(short = 'F', long = "formula-file")]
        formula_files: Vec<PathBuf>,

        /// Formulas to check.
        #[arg(short = 'f', long = "formula")]
        formulas: Vec<String>,

        /// State machine definition.
        state_machine: Option<String>,
    },
}

#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    #[command(subcommand)]
    command: Command,

    /// Whether to enable debug mode
    #[arg(short = 'd', long = "debug", default_value_t = false)]
    debug: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.command {
        Command::Check { .. } => todo!("Algorithms not Implemented yet"),
        Command::Parse { grammar, input } => {
            match grammar {
                Grammar::Formula => {
                    match Formula::new(&input) {
                        Ok(result) => if args.debug {
                            println!("[OK]: {result:?}")
                        } else { 
                            println!("[OK]: {input}")
                        },
                        Err(error) => if args.debug {
                            println!("[ERROR]: {error:?}")
                        } else {
                            println!("[ERROR]: not valid formula{error}")
                        },
                    }
                }

                Grammar::StateMachine => {
                    match StateMachine::new(&input) {
                        Ok(result) => if args.debug {
                            println!("[OK]: {result:?}")
                        } else { 
                            println!("[OK]: {input}")
                        },
                        Err(error) => if args.debug {
                            println!("[ERROR]: {error:?}")
                        } else {
                            println!("[ERROR]: not valid state machine{error}")
                        },
                    }
                }
            }
        }
    }

    Ok(())
}
