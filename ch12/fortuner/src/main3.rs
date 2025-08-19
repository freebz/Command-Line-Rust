use anyhow::{anyhow, Result};
use clap::Parser;
use regex::RegexBuilder;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `fortune`의 러스트 버전
pub struct Args {
    /// 입력 파일 또는 디렉터리
    #[arg(required(true), value_name = "FILE")]
    sources: Vec<String>,

    /// 패턴
    #[arg(short('m'), long)]
    pattern: Option<String>,

    /// 대소문자를 구분하지 않는 패턴 매칭
    #[arg(short, long)]
    insensitive: bool,

    /// 랜덤 시드
    #[arg(short, long, value_parser(clap::value_parser!(u64)))]
    seed: Option<u64>,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    let pattern = args
        .pattern
        .map(|val: String| {
            RegexBuilder::new(val.as_str())
                .case_insensitive(args.insensitive)
                .build()
                .map_err(|_| anyhow!(r#"Invalid --pattern "{val}""#))
        })
        .transpose()?;
    
    println!("{pattern:?}");
    Ok(())
}