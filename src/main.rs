//! Command line front end for the delimited field splitter.

mod parser;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use parser::{format_record, split_records, SplitOptions};

const USAGE: &str = r#"usage: fsplit <file> [options]

options:
  --delim <char>         field separator (default ,)
  --quote <char>         quote character (default ")
  --escape <char|none>   escape character (default \)
  --output-delim <char>  separator used when printing (default tab)
  --skip-blank           drop blank lines instead of emitting an empty field
  --number               prefix each record with its 1-based line number
  -h, --help             print this message"#;

struct Cli {
    input: String,
    options: SplitOptions,
    output_delim: char,
    skip_blank: bool,
    number: bool,
}

fn parse_char(raw: &str) -> Option<char> {
    let mut chars = raw.chars();
    match (chars.next(), chars.next()) {
        (Some(value), None) => Some(value),
        _ => None,
    }
}

fn single_char(raw: &str, flag: &str) -> Result<char, String> {
    parse_char(raw).ok_or_else(|| format!("{flag} expects exactly one character"))
}

fn parse_args(args: &[String]) -> Result<Cli, String> {
    let mut input: Option<String> = None;
    let mut options = SplitOptions::default();
    let mut output_delim = '\t';
    let mut skip_blank = false;
    let mut number = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Err(String::from("help requested")),
            "--skip-blank" => skip_blank = true,
            "--number" => number = true,
            "--delim" | "--quote" | "--escape" | "--output-delim" => {
                let value = args
                    .get(index + 1)
                    .ok_or_else(|| format!("{arg} expects a value"))?;
                let value = value.as_str();
                match arg {
                    "--delim" => options.delimiter = single_char(value, arg)?,
                    "--quote" => options.quote = single_char(value, arg)?,
                    "--escape" => {
                        options.escape = if value == "none" {
                            None
                        } else {
                            Some(single_char(value, arg)?)
                        }
                    }
                    _ => output_delim = single_char(value, arg)?,
                }
                index += 1;
            }
            other if other.starts_with("--") => return Err(format!("unknown flag {other}")),
            other => {
                if input.is_some() {
                    return Err(String::from("only one input file is accepted"));
                }
                input = Some(other.to_string());
            }
        }
        index += 1;
    }
    let input = input.ok_or_else(|| String::from("missing input file"))?;
    Ok(Cli { input, options, output_delim, skip_blank, number })
}

fn run(cli: &Cli) -> Result<(), String> {
    cli.options.validate().map_err(|error| error.to_string())?;
    let text = fs::read_to_string(&cli.input)
        .map_err(|error| format!("cannot read {}: {error}", cli.input))?;
    let records = split_records(&text, &cli.options, cli.skip_blank)
        .map_err(|error| error.to_string())?;
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    for record in &records {
        let label = if cli.number { Some(record.line) } else { None };
        let line = format_record(&record.fields, cli.output_delim, label);
        writeln!(handle, "{line}").map_err(|error| format!("cannot write output: {error}"))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let cli = match parse_args(&args) {
        Ok(cli) => cli,
        Err(message) => {
            if message == "help requested" {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}
