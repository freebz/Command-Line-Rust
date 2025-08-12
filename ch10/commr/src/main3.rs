use anyhow::{anyhow, bail, Result};
use clap::{ArgAction, Parser};
use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `comm`의 러스트 버전
pub struct Args {
    /// 입력 파일 1
    #[arg()]
    file1: String,

    /// 입력 파일 2
    #[arg()]
    file2: String,

    /// 1번 열을 숨긴다.
    #[arg(short('1'), action(ArgAction::SetFalse))]
    show_col1: bool,

    /// 2번 열을 숨긴다.
    #[arg(short('2'), action(ArgAction::SetFalse))]
    show_col2: bool,

    /// 3번 열을 숨긴다.
    #[arg(short('3'), action(ArgAction::SetFalse))]
    show_col3: bool,

    /// 대소문자를 구분하지 않는 줄 비교
    #[arg(short)]
    insensitive: bool,

    /// 출력 구분 기호
    #[arg(short, long("output-delimiter"), default_value = "\t")]
    delimiter: String,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(
            File::open(filename).map_err(|e| anyhow!("{filename}: {e}"))?,
        ))),
    }
}

fn run(args: Args) -> Result<()> {
    let file1 = &args.file1;
    let file2 = &args.file2;

    if file1 == "-" && file2 == "-" {
        bail!(r#"Both input files cannot be STDIN ("-")"#);
    }

    let _fh1 = open(file1)?;
    let _fh2 = open(file2)?;
    println!(r#"Opened "{file1}" and "{file2}""#);

    Ok(())
}