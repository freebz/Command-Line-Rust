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

    let entries = find_files(&args.files, args.recursive);
    for entry in entries {
        match entry {
            Err(e) => eprintln!("{e}"),
            Ok(filename) => println!(r#"file "{filename}""#),
        }
    }
    
    Ok(())
}

fn find_files(paths: &[String], recursive: bool) -> Vec<Result<String>> {
    unimplemented!();
}

#[cfg(test)]
mod tests {
    use super::find_files;
    use rand::{distributions::Alphanumeric, Rng};

    #[test]
    fn test_find_files() {
        // 함수가 존재 여부가 확실한 파일을 찾는지 확인한다.
        let files = find_files(&["./tests/inputs/fox.txt".to_string()], false);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].as_ref().unwrap(), "./tests/inputs/fox.txt");

        // 재귀 옵션 없이 디렉터리를 줬다면 거부해야 한다.
        let files = find_files(&["./tests/inputs".to_string()], false);
        assert_eq!(files.len(), 1);
        if let Err(e) = &files[0] {
            assert_eq!(e.to_string(), "./tests/inputs is a directory");
        }

        // 함수가 디렉터리에 있는 파일 네 개를 재귀적으로 찾는지 확인한다.
        let res = find_files(&["./tests/inputs".to_string()], true);
        let mut files: Vec<String> = res
            .iter()
            .map(|r| r.as_ref().unwrap().replace("\\", "/"))
            .collect();
        files.sort();
        assert_eq!(files.len(), 4);
        assert_eq!(
            files,
            vec![
                "./tests/inputs/bustle.txt",
                "./tests/inputs/empty.txt",
                "./tests/inputs/fox.txt",
                "./tests/inputs/nobody.txt",
            ]
        );

        // 존재하지 않는 파일을 표현하기 위해서 랜덤 문자열을 생성한다.
        let bad: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(7)
            .map(char::from)
            .collect();
        
        // 함수가 문제 있는 파일을 오류로 반환하는지 확인한다.
        let files = find_files(&[bad], false);
        assert_eq!(files.len(), 1);
        assert!(files[0].is_err());
    }
}