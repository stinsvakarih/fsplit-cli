mod parser;

use std::process::ExitCode;

use parser::SplitOptions;

fn main() -> ExitCode {
    let options = SplitOptions::default();
    eprintln!("delimiter {:?}, quote {:?}", options.delimiter, options.quote);
    ExitCode::SUCCESS
}
