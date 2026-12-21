//! Main CLI interface.

use ::std::path::PathBuf;
use ::std::time::Instant;

use ::clap::ArgGroup;
use ::clap::Parser;
use ::clap::Subcommand;
use ::clap::CommandFactory;
use ::clap::ValueEnum;

use ::clap_complete::generate;
use ::clap_complete::shells::Shell;

use ::delta_e::eval::Algorithm;
use ::delta_e::eval::satisfies;
use ::delta_e::formula::Formula;
use ::delta_e::state_machine::StateMachine;


/// The exit code when a formula is not satisfied.
const EXIT_NON_SATISFIED_FORMULA: i32 = 3;

/// The exit code when the state machine is malformed.
const EXIT_INVALID_STATE_MACHINE_INPUT: i32 = 4;

/// The exit code when a formula is malformed.
const EXIT_INVALID_FORMULA_INPUT: i32 = 5;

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

    /// Generate shell completions for a shell.
    Completions {
        /// The shell to generate completions for.
        #[arg(value_enum)]
        shell: Shell,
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
#[command(name = env!("CARGO_PKG_NAME"))]
#[command(about = env!("CARGO_PKG_DESCRIPTION"))]
#[command(author = env!("CARGO_PKG_AUTHORS"))]
#[command(version)]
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

        // Generate shell completions
        Command::Completions { shell } => {
            let mut cmd = Args::command();
            let generator = shell;
            let bin_name = env!("CARGO_PKG_NAME");
            let buf = &mut ::std::io::stdout();
            generate(generator, &mut cmd, bin_name, buf);
        },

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

            if args.debug {
                println!("parsing state machine");
            }

            let start_time_parsing_state_machine = match args.print_timing {
                true => Some(Instant::now()),
                false => None,
            };

            let state_machine = match StateMachine::try_from(state_machine.as_str()) {
                Ok(state_machine) => state_machine,
                Err(error) => {
                    eprintln!("[ERROR]: not a valid state machine{error}");
                    ::std::process::exit(EXIT_INVALID_STATE_MACHINE_INPUT);
                }
            };

            if let Some(time) = start_time_parsing_state_machine {
                println!(
                    "parsing state machine took: {:?}",
                    time.elapsed()
                );
            }
            
            formulas.reserve(formula_files.len());
            for file in formula_files {
                let formula = ::std::fs::read_to_string(file)?;
                formulas.push(formula);
            }

            for formula in formulas {

                let start_time_parsing_formula = match args.print_timing {
                    true => Some(Instant::now()),
                    false => None,
                };

                let formula = match Formula::try_from(formula.as_str()) {
                    Ok(formula) => formula,
                    Err(error) => if ignore_formula_parse_error {
                        println!("[WARNING]: skipping invalid formula{error}");
                        continue;
                    } else {
                        println!("[ERROR]: not valid formula{error}");
                        ::std::process::exit(EXIT_INVALID_FORMULA_INPUT);
                    },
                };
                
                if let Some(time) = start_time_parsing_formula {
                    println!(
                        "parsing formula took: {:?}",
                        time.elapsed()
                    );
                }
                
                println!("Checking formula: {formula}");

                let start_time_checking_formula = match args.print_timing {
                    true => Some(Instant::now()),
                    false => None,
                };

                let satisfied = satisfies(
                    &state_machine,
                    &formula,
                    &algorithm,
                );

                if let Some(time) = start_time_checking_formula {
                    println!(
                        "checking formula took: {:?}",
                        time.elapsed(),
                    );
                }
                
                if satisfied {
                    println!("  ==> satisfied");
                } else {
                    println!("  ==> not satisfied");
                    if exit_on_formula_fail {
                        ::std::process::exit(EXIT_NON_SATISFIED_FORMULA);
                    }
                }
            }
        },

        
        Command::Parse { grammar, input } => match grammar {

            Grammar::Formula => match Formula::try_from(input.as_str()) {
                
                Ok(result) => if args.debug {
                    println!("[OK]: {result:?}")
                } else { 
                    println!("[OK]: {result}")
                },

                Err(error) => if args.debug {
                    println!("[ERROR]: {error:?}");
                    ::std::process::exit(1);
                } else {
                    println!("[ERROR]: not valid formula{error}");
                    ::std::process::exit(1);
                },
            }

            Grammar::StateMachine => match StateMachine::try_from(input.as_str()) {
                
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

    Ok(())
}
