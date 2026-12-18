use std::fs;
use std::io;
use std::num;
use clap::Parser;

#[derive(Parser)]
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

fn parse_pattern(pattern: &str) -> Result<Vec<u8>, num::ParseIntError> {
    let bytes = pattern
        .split_whitespace()
        .map(|x| u8::from_str_radix(x, 16))
        .collect();
 
    return bytes;
}

fn find_pattern(data: &[u8], pattern: &[u8]) -> Vec<usize> {
    let mut matches: Vec<usize> = Vec::new();

    for (i, window) in data.windows(pattern.len()).enumerate() {
        if window == pattern {
            matches.push(i)
        }
    }

    return matches;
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

    let file_bytes: Vec<u8> = read_binary(&args.path).expect("Failed to read binary");
    let pattern_bytes = if args.string {
        args.pattern.as_bytes().to_vec()
    } else {
        parse_pattern(&args.pattern).expect("Invalid hex pattern")
    };

    let offsets = find_pattern(&file_bytes, &pattern_bytes);

    print_finds(&offsets, &args.pattern);
}
