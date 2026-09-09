use std::env;
use std::process::ExitCode;

use rlpenc::encode_hex;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let input = match args.next() {
        Some(value) => value,
        None => {
            print_usage();
            return ExitCode::from(2);
        }
    };

    if input == "-h" || input == "--help" {
        print_usage();
        return ExitCode::SUCCESS;
    }

    if args.next().is_some() {
        eprintln!("error: pass one comma-separated input string");
        return ExitCode::from(2);
    }

    match encode_hex(&input) {
        Ok(hex) => {
            println!("{hex}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn print_usage() {
    println!("rlpenc - encode nested byte lists as RLP hex");
    println!();
    println!("Usage: rlpenc <items>");
    println!("Example: rlpenc 0x01,0x02,0x03");
    println!("Lists:   rlpenc [0x01,0x02],0x03");
}
