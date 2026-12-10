mod ohmic;
use ohmic::*;
use std::{env::args, process::exit};

const EXIT_SUCCESS_CODE: i32 = 0;
const EXIT_FAIL_CODE: i32 = 1;

fn help_text() -> String {
    format!(
        r#"Ohmic {version} -Ohm's law calculator 

USAGE : 
    {name} <KNOWN1> <VALUE1> <KNOWN1> <VALUE2>

KNOWN VALUES : 
    v, voltage      Voltage in volts 
    i, current      Current in amperes  
    r, resistance   Resistance in ohms  
    p, power power in watts   
OPTIONS : 
    -h , --help     Show this help menu 
    -v , --version  Show version
EXMAPLE : 
    ohmic v 220 i 2
    ohmic r 10 c 1.5
"#,
        version = env!("CARGO_PKG_NAME"),
        name = env!("CARGO_PKG_NAME")
    )
}

fn version_text() -> String {
    format!(
        "{} : {} - {} - {}\n{}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_LICENSE"),
        env!("CARGO_PKG_AUTHORS"),
        env!("CARGO_PKG_DESCRIPTION")
    )
}

fn is_valid_option(option: &str) -> bool {
    matches!(
        option,
        "v" | "voltage" | "i" | "current" | "r" | "resistance" | "p" | "power"
    )
}
fn parse_number(value: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .map_err(|_| format!("Error: '{}' is not anumber", value))
}
fn run(args: &[String]) -> Result<OhmResult, String> {
    match args.len() {
        2 => {
            let arg = args[1].as_str();
            if matches!(arg, "-h" | "--help") {
                println!("{}", help_text());
            } else if matches!(arg, "-v" | "--version") {
                println!("{}", version_text());
            } else {
                println!("Error : Invalid option , use -h or --help ");
                exit(EXIT_FAIL_CODE);
            }
            exit(EXIT_SUCCESS_CODE);
        }
        5 => {
            let (known_1, known_2) = (args[1].as_str(), args[3].as_str());
            let (first, second) = (args[2].as_str(), args[4].as_str());
            let mut is_valid = true;
            if !is_valid_option(known_1) {
                println!("Error : Invalid option '{}' ", known_1);
                is_valid = false;
            }
            if !is_valid_option(known_2) {
                println!("Error : Invalid option '{}' ", known_2);
                is_valid = false;
            }
            if is_valid {
                let first_value = parse_number(first)?;
                let second_value = parse_number(second)?;
                //use  ohmic calculator :
                // 1- make function to hande known_pair object
                Ok(ohmic::OhmCalculator {
                    pair: KnownPair::generate(known_1, known_2)?,
                    first: first_value,
                    second: second_value,
                }
                .calc()?)
            } else {
                Err("Error : Fail to calculate , use -h or --help".to_string())
            }
        }
        _ => Err("Error : invalid option , use -h or --help ".to_string()),
    }
}
fn main() {
    let args: Vec<String> = args().collect();
    match run(&args) {
        Ok(res) => {
            res.display();
        }
        Err(e) => {
            println!("{e}");
            exit(EXIT_FAIL_CODE);
        }
    }
}
