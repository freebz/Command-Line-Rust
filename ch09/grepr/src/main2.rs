use anyhow::{anyhow, Result};
use clap::Parser;
use regex::RegexBuilder;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `grep`의 러스트 버전
struct Args {
    /// 검색 패턴
    #[arg()]
    pattern: String,

    /// 입력 파일(들)
    #[arg(default_value = "-", value_name = "FILE")]
    files: Vec<String>,

    /// 대소문자 구분
    #[arg(short, long)]
    insensitive: bool,

    /// 재귀 검색
    #[arg(short, long)]
    recursive: bool,

    /// 등장 횟수 세기
    #[arg(short, long)]
    count: bool,

    /// 거꾸로 매칭
    #[arg(short('v'), long("invert-match"))]
    invert: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    let pattern = RegexBuilder::new(&args.pattern)
        .case_insensitive(args.insensitive)
        .build()
        .map_err(|_| anyhow!(r#"Invalid pattern "{}""#, args.pattern))?;
    println!(r#"pattern "{pattern}""#);
    Ok(())
}
