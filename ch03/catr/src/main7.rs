use anyhow::Result;
use clap::Parser;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `cat`의 러스트 버전
struct Args {
    /// 입력 파일(들)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// 줄 번호를 매긴다.
    #[arg(
        short('n'),
        long("number"),
        conflicts_with("number_nonblank_lines")
    )]
    number_lines: bool,

    /// 빈 줄이 아닐 때만 번호를 매긴다.
    #[arg(short('b'), long("number-nonblank"))]
    number_nonblank_lines: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    for filename in args.files {
        match open(&filename) {
            Err(err) => eprintln!("Failed to open {filename}: {err}"),
            Ok(mut file) => {
                let mut prev_num = 0;
                let mut line = String::new();
                while file.read_line(&mut line)? > 0 {
                    if args.number_lines {
                        prev_num += 1;
                        print!("{prev_num:>6}\t{line}");
                    } else if args.number_nonblank_lines {
                        if line.trim().is_empty() {
                            print!("{line}");
                        } else {
                            prev_num += 1;
                            print!("{prev_num:>6}\t{line}");
                        }
                    } else {
                        print!("{line}");
                    }
                    line.clear();
                }
            }
        }
    }
    Ok(())
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}