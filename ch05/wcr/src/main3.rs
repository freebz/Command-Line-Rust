use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
/// `wc`의 러스트 버전
struct Args {
    /// 입력 파일(들)
    #[arg(value_name = "FILE", default_value = "-")]
    files: Vec<String>,

    /// 줄 수를 보여준다.
    #[arg(short, long)]
    lines: bool,

    /// 단어 수를 보여준다.
    #[arg(short, long)]
    words: bool,

    /// 바이트 수를 보여준다.
    #[arg(short('c'), long)]
    bytes: bool,

    /// 문자 수를 보여준다.
    #[arg(short('m'), long, conflicts_with("bytes"))]
    chars: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(mut args: Args) -> Result<()> {
    if [args.words, args.bytes, args.chars, args.lines]
        .iter()
        .all(|v| v == &false)
    {
        args.lines = true;
        args.words = true;
        args.bytes = true;
    }
    println!("{args:#?}");
    Ok(())
}