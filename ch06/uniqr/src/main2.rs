use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `uniq`의 러스트 버전
struct Args {
    /// 입력 파일
    #[arg(value_name = "IN_FILE", default_value = "-")]
    in_file: String,

    /// 출력 파일
    #[arg(value_name = "OUT_FILE")]
    out_file: Option<String>,

    /// 횟수를 보여준다.
    #[arg(short, long)]
    count: bool,
}

fn main() {
    let args = Args::parse();
    println!("{:?}", args);
}
