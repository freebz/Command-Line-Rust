use clap::Parser;

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// `cal`의 러스트 버전
struct Args {
    /// 연도 (1-9999)
    #[arg(value_parser(clap::value_parser!(i32).range(1..=9999)))]
    year: Option<i32>,

    /// 월 이름이나 숫자 (1-12)
    #[arg(short)]
    month: Option<String>,

    /// 현재 연도를 전부 보여준다.
    #[arg(short('y'), long("year"), conflicts_with_all(["month", "year"]))]
    show_current_year: bool,
}

fn main() {
    let args = Args::parse();
    println!("{args:?}");
}
