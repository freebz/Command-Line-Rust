use clap::{ArgAction, Parser};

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
    let args = Args::parse();
    println!("{:#?}", args);
}
