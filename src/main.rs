mod ohmic;

use ohmic::cli_parser;

use std::{env::args, process::exit};

fn main() {
    let args: Vec<String> = args().collect();
    match cli_parser::run(&args) {
        Ok(res) => {
            res.display();
        }
        Err(e) => {
            println!("{e}");
            exit(cli_parser::EXIT_FAIL_CODE);
        }
    }
}
