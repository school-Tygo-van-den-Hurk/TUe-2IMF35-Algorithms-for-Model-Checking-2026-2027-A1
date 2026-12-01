//! Main CLI for this assignment.

use ::chrono::Local;
use ::clap::ArgGroup;
use ::clap::Parser;
use ::clap::Subcommand;
use ::clap::ValueEnum;
use ::tue_2imf35_a1::algo::Algorithm;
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
    #[command(group(ArgGroup::new("state-machine").required(true).multiple(false)))]
    Eval {
        /// Formulas to check.
        #[arg(short = 'f', long = "formula")]
        formulas: Vec<String>,

        /// Formula files to check.
        #[arg(short = 'F', long = "formula-file")]
        formula_files: Vec<PathBuf>,

        /// State machine definition.
        #[arg(short = 's', long = "state-machine", group = "state-machine")]
        state_machine: Option<String>,

        /// File of a state machine definition.
        #[arg(short = 'S', long = "state-machine-file", group = "state-machine")]
        state_machine_file: Option<PathBuf>,

        /// Whether to fail when a formula fails to parse.
        #[arg(short = 'i', long, default_value_t = false)]
        ignore_formula_parse_error: bool,

        /// Whether or not to fail if a single formula does not hold for the machine.
        #[arg(short = 'e', long, default_value_t = false)]
        exit_on_formula_fail: bool,

        /// The algorithm to check whether or not the state machine satisfies a formula.
        #[arg(short = 'a', long, default_value_t = Algorithm::default())]
        algorithm: Algorithm,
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

    /// Whether to print time stamps
    #[arg(short = 't', long, default_value_t = false)]
    print_timing: bool
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.command {
        
        Command::Eval { 
            formula_files,
            mut formulas,
            state_machine,
            state_machine_file,
            ignore_formula_parse_error,
            exit_on_formula_fail,
            algorithm,
            ..
        } => {
            let state_machine = match (state_machine, state_machine_file) {
                (None, None) | (Some(_), Some(_)) => unreachable!("cli def disallows it"),
                (None, Some(file)) => ::std::fs::read_to_string(file)?,
                (Some(definition), None) => definition,
            };

            if args.print_timing {
                let time = Local::now().format("%H:%M:%S%.9f");
                println!("[{time}] Begin parsing state machine")
            }

            let state_machine = match StateMachine::new(&state_machine) {
                Ok(state_machine) => state_machine,
                Err(error) => {
                    eprintln!("[ERROR]: not a valid state machine{error}");
                    ::std::process::exit(1);
                }
            };

            if args.print_timing {
                let time = Local::now().format("%H:%M:%S%.9f");
                println!("[{time}] Done parsing state machine");
            }

            formulas.reserve(formula_files.len());
            for file in formula_files {
                let formula = ::std::fs::read_to_string(file)?;
                formulas.push(formula);
            }

            for formula in formulas {
                println!("Checking formula: {}", formula.trim());

                if args.print_timing {
                    let time = Local::now().format("%H:%M:%S%.9f");
                    println!("[{time}] Begin parsing formula");
                }

                let formula = Formula::try_from(formula.as_str());
                let formula = match formula {
                    Ok(formula) => formula,
                    Err(error) => if ignore_formula_parse_error {
                        println!("[WARNING]: not valid formula{error}");
                        continue;
                    } else {
                        println!("[ERROR]: not valid formula{error}");
                        ::std::process::exit(1);
                    },
                };

                if args.print_timing {
                    let time = Local::now().format("%H:%M:%S%.9f");
                    println!("[{time}] Done parsing formula");
                    println!("[{time}] Evaluating formula");
                }
                    
                let evaluator = state_machine.eval()
                    .algorithm(algorithm.clone())
                    .formula(formula);
                
                if evaluator.check() {
                    println!("  ==> satisfied");
                } else {
                    println!("  ==> not satisfied");
                    if exit_on_formula_fail {
                        ::std::process::exit(1);
                    }
                }

                if args.print_timing {
                    let time = Local::now().format("%H:%M:%S%.9f");
                    println!("[{time}] Done evaluating formula");
                }
            }
        },
        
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
                            println!("[ERROR]: {error:?}");
                            ::std::process::exit(1);
                        } else {
                            println!("[ERROR]: not valid formula{error}");
                            ::std::process::exit(1);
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
                            println!("[ERROR]: {error:?}");
                            ::std::process::exit(1);
                        } else {
                            println!("[ERROR]: not valid state machine{error}");
                            ::std::process::exit(1);
                        },
                    }
                }
            }
        }
    }

    Ok(())
}
