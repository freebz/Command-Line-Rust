use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about)]
/// `head`의 러스트 버전
struct Args {
    /// 입력 파일(들)
    #[arg(default_value = "-", value_name = "FILE")]
    files: Vec<String>,

    /// 줄 수
    #[arg(
        short('n'),
        long,
        default_value = "10",
        value_name = "LINES",
        value_parser = clap::value_parser!(u64).range(1..)
    )]
    lines: u64,

    /// 바이트 수
    #[arg(
        short('c'),
        long,
        value_name = "BYTES",
        conflicts_with("lines"),
        value_parser = clap::value_parser!(u64).range(1..)
    )]
    bytes: Option<u64>,
}

fn main() {
    let args = Args::parse();
    println!("{:#?}", args);
}
