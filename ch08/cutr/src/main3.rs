use anyhow::Result;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `cutr`의 러스트 버전
struct Args {
    /// 입력 파일(들)
    #[arg(default_value = "-")]
    files: Vec<String>,

    /// 필드 구분 기호
    #[arg(short, long, value_name = "DELIMITER", default_value = "\t")]
    delimiter: String,

    #[command(flatten)]
    extract: ArgsExtract,
}

#[derive(Debug, clap::Args)]
#[group(required = true, multiple = false)]
struct ArgsExtract {
    /// 선택한 필드
    #[arg(short, long, value_name = "FIELDS")]
    fields: Option<String>,

    /// 선택한 바이트
    #[arg(short, long, value_name = "BYTES")]
    bytes: Option<String>,

    /// 선택한 문자
    #[arg(short, long, value_name = "CHARS")]
    chars: Option<String>,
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