use std::fs;
use std::io;
use std::num;
use clap::Parser;

#[derive(Parser)]
#[command(
    name = "mlch",
    version,
    about = "Search for byte patterns and strings in binary files",
    arg_required_else_help = true,
    override_usage = "mlch [-b | -s] <PATTERN> <PATH>",
    after_help = "Examples:
    mlch -b \"FF ?? B8\" example.bin
    mlch -s \"Hello World\" program.exe"
)]
struct Cli {
    #[arg(short, long, conflicts_with = "string")]
    bytes: bool,

    #[arg(short, long, conflicts_with = "bytes")]
    string: bool,

    pattern: String,
    path: std::path::PathBuf,
}

fn read_binary(path: &std::path::PathBuf) -> Result<Vec<u8>, io::Error> {
    let bytes = fs::read(path);
    
    return bytes;
}

fn parse_pattern(pattern: &str) -> Result<Vec<Option<u8>>, num::ParseIntError> {
    let bytes = pattern
        .split_whitespace()
        .map(|x| match x {
            "??" => Ok(None),
            _ => u8::from_str_radix(x,16).map(Some),
        })
        .collect();

    return bytes;
}

fn find_pattern(data: &[u8], pattern: &[Option<u8>]) -> Vec<usize> {
    let mut offsets = Vec::new();

    if pattern.is_empty() {
        return offsets;
    }

    for (i, window) in data.windows(pattern.len()).enumerate() {
        let mut matched = true;

        for j in 0..pattern.len() {
            if matches!(pattern[j], Some(byte) if byte != window[j]) {
                matched = false;
                break;
            }
        }

        if matched {
            offsets.push(i);
        }
    }

    return offsets;
}

fn print_finds(offsets: &[usize], pattern: &str) {
    if !offsets.is_empty() {
        println!("Found matches for pattern: {}", pattern);

        for offset in offsets {
        println!("\t{:#x}", offset);
        }
    } else {
        println!("Found no matches for pattern: {}", pattern);
    }
}

fn main(){
    let args = Cli::parse();
    println!("pattern: {:?}, path: {:?}", args.pattern, args.path);

    let file_bytes: Vec<u8> = read_binary(&args.path).unwrap_or_else(|err| {
            eprintln!("Failed to read '{}': {}", args.path.display(), err);
            std::process::exit(1);
        });
    let pattern_bytes = if args.string {
        args.pattern.bytes().map(Some).collect()
    } else {
        parse_pattern(&args.pattern).unwrap_or_else(|err| {
            eprintln!("Invalid hex pattern: {}", err);
            std::process::exit(1);
        })
    };

    let offsets = find_pattern(&file_bytes, &pattern_bytes);

    print_finds(&offsets, &args.pattern);
}
