mod cli_parser;
mod ohmic;

use cli_parser::*;
use std::{env::args, process::exit};

const EXIT_SUCCESS_CODE: i32 = 0;
const EXIT_FAIL_CODE: i32 = 1;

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
