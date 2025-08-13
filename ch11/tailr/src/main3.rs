use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `tail`의 러스트 버전
struct Args {
    /// 입력 파일(들)
    #[arg(required = true)]
    files: Vec<String>,

    /// 줄 수
    #[arg(value_name = "LINES", short('n'), long, default_value = "10")]
    lines: String,

    /// 바이트 수
    #[arg(value_name = "BYTES", short('c'), long, conflicts_with("lines"))]
    bytes: Option<String>,

    /// 헤더 숨김
    #[arg(short, long)]
    quiet: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(_args: Args) -> Result<()> {
    Ok(())
}
