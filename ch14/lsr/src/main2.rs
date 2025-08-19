use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `ls`의 러스트 버전
pub struct Args {
    /// 파일이나 디렉터리, 혹은 둘 모두
    #[arg(default_value = ".")]
    paths: Vec<String>,

    /// 긴 목록
    #[arg(short, long)]
    long: bool,

    /// 모든 파일을 표시한다.
    #[arg(short('a'), long("all"))]
    show_hidden: bool,
}

fn main() {
    let args = Args::parse();
    println!("{args:?}");
}
