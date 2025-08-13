use crate::TakeValue::*;
use anyhow::{anyhow, bail, Result};
use clap::Parser;
use once_cell::sync::OnceCell;
use regex::Regex;
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
};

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

#[derive(Debug, PartialEq)]
enum TakeValue {
    PlusZero,
    TakeNum(i64),
}

static NUM_RE: OnceCell<Regex> = OnceCell::new();

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    let lines = parse_num(args.lines)
        .map_err(|e| anyhow!("illegal line count -- {e}"))?;
    
    let bytes = args
        .bytes
        .map(parse_num)
        .transpose()
        .map_err(|e| anyhow!("illegal byte count -- {e}"))?;

    let num_files = args.files.len();
    for (file_num, filename) in args.files.iter().enumerate() {
        match File::open(&filename) {
            Err(err) => eprintln!("{filename}: {err}"),
            Ok(file) => {
                if !args.quiet && num_files > 1 {
                    println!(
                        "{}==> {filename} <==",
                        if file_num > 0 { "\n" } else { "" },
                    );
                }

                let (total_lines, total_bytes) = count_lines_bytes(&filename)?;
                let file = BufReader::new(file);
                if let Some(num_bytes) = &bytes {
                    print_bytes(file, &num_bytes, total_bytes)?;
                } else {
                    print_lines(file, &lines, total_lines)?;
                }
            }
        }
    }

    Ok(())
}

fn parse_num(val: String) -> Result<TakeValue> {
    let num_re = NUM_RE.get_or_init(|| Regex::new(r"^([+-])?(\d+)$").unwrap());

    match num_re.captures(&val) {
        Some(caps) => {
            let sign = caps.get(1).map_or("-", |m| m.as_str());
            let signed_num =
                format!("{sign}{}", caps.get(2).unwrap().as_str());
            
            if let Ok(num) = signed_num.parse() {
                if sign == "+" && num == 0 {
                    Ok(PlusZero)
                } else {
                    Ok(TakeNum(num))
                }
            } else {
                bail!(val)
            }
        }
        _ => bail!(val)
    }
}

// --------------------------------------------------
// We have to specify the type and assign to a variable here because
// &['+', '-'] has the type &[char; 2], and we want to coerce it to
// a slice, not a reference to an array.
//
// One day in the future we will be able to say
// val.starts_with(['+', '-'].as_slice())
// but array_methods are currently an unstable nightly feature.
// --------------------------------------------------
// fn parse_num(val: String) -> Result<TakeValue> {
//     let signs: &[char] = &['+', '-'];
//     let res = val
//         .starts_with(signs)
//         .then(|| val.parse())
//         .unwrap_or_else(|| val.parse().map(i64::wrapping_neg));
//    
//     match res {
//         Ok(num) => {
//             if num == 0 && val.starts_with('+') {
//                 Ok(PlusZero)
//             } else {
//                 Ok(TakeNum(num))
//             }
//         }
//         _ => bail!(val),
//     }
// }

fn count_lines_bytes(filename: &str) -> Result<(i64, i64)> {
    let mut file = BufReader::new(File::open(filename)?);
    let mut num_lines = 0;
    let mut num_bytes = 0;
    let mut buf = Vec::new();
    loop {
        let bytes_read = file.read_until(b'\n', &mut buf)?;
        if bytes_read == 0 {
            break;
        }
        num_lines += 1;
        num_bytes += bytes_read as i64;
        buf.clear();
    }
    Ok((num_lines, num_bytes))
}

fn print_lines(
    mut file: impl BufRead,
    num_lines: &TakeValue,
    total_lines: i64,
) -> Result<()> {
    if let Some(start) = get_start_index(num_lines, total_lines) {
        let mut line_num = 0;
        let mut buf = Vec::new();
        loop {
            let bytes_read = file.read_until(b'\n', &mut buf)?;
            if bytes_read == 0 {
                break;
            }
            if line_num >= start {
                print!("{}", String::from_utf8_lossy(&buf));
            }
            line_num += 1;
            buf.clear();
        }
    }

    Ok(())
}

fn get_start_index(take_val: &TakeValue, total: i64) -> Option<u64> {
    match take_val {
        PlusZero => {
            if total > 0 {
                Some(0)
            } else {
                None
            }
        }
        TakeNum(num) => {
            if num == &0 || total == 0 || num > &total {
                None
            } else {
                let start = if num < &0 { total + num } else { num - 1 };
                Some(if start < 0 { 0 } else { start as u64 })
            }
        }
    }
}

fn print_bytes<T: Read + Seek>(
    mut file: T,
    num_bytes: &TakeValue,
    total_bytes: i64,
) -> Result<()> {
    if let Some(start) = get_start_index(num_bytes, total_bytes) {
        file.seek(SeekFrom::Start(start))?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        if !buffer.is_empty() {
            print!("{}", String::from_utf8_lossy(&buffer));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        count_lines_bytes, get_start_index, parse_num, TakeValue::*,
    };

    #[test]
    fn test_parse_num() {
        // 모든 정수는 음수로 해석되어야 한다.
        let res = parse_num("3".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(-3));

        // 앞에 "+"를 붙이면 양수가 되어야 한다.
        let res = parse_num("+3".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(3));

        // 명시적으로 "-"를 붙인 값은 음수가 되어야 한다.
        let res = parse_num("-3".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(-3));

        // 0은 0이다.
        let res = parse_num("0".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(0));

        // +0은 특별하다.
        let res = parse_num("+0".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), PlusZero);

        // 경계 테스트.
        let res = parse_num(i64::MAX.to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(i64::MIN + 1));

        let res = parse_num((i64::MIN + 1).to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(i64::MIN + 1));

        let res = parse_num(format!("+{}", i64::MAX));
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(i64::MAX));

        let res = parse_num(i64::MIN.to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), TakeNum(i64::MIN));

        // 부동소수점 값은 유효하지 않다.
        let res = parse_num("3.14".to_string());
        assert!(res.is_err());
        assert_eq!(res.unwrap_err().to_string(), "3.14");

        // 정수가 아닌 문자열은 모두 유효하지 않다.
        let res = parse_num("foo".to_string());
        assert!(res.is_err());
        assert_eq!(res.unwrap_err().to_string(), "foo");
    }

    #[test]
    fn test_count_lines_bytes() {
        let res = count_lines_bytes("tests/inputs/one.txt");
        assert!(res.is_ok());
        let (lines, bytes) = res.unwrap();
        assert_eq!(lines, 1);
        assert_eq!(bytes, 24);

        let res = count_lines_bytes("tests/inputs/twelve.txt");
        assert!(res.is_ok());
        let (lines, bytes) = res.unwrap();
        assert_eq!(lines, 12);
        assert_eq!(bytes, 63);
    }

    #[test]
    fn test_get_start_index() {
        // 빈 파일(0 줄/바이트)에서 +0은 None을 반환한다.
        assert_eq!(get_start_index(&PlusZero, 0), None);

        // 비어 있지 않은 파일에서 +0은 줄/바이트 수보다 하나 작은 색인을 반환한다.
        assert_eq!(get_start_index(&TakeNum(0), 1), None);

        // 빈 파일에서 임의의 줄/바이트를 가져오려고 하면 Noned을 반환한다.
        assert_eq!(get_start_index(&TakeNum(1), 0), None);

        // 사용 가능한 것보다 더 많은 줄/바이트를 가져오려고 하면 None을 반환한다.
        assert_eq!(get_start_index(&TakeNum(2), 1), None);

        // 시작 줄/바이트가 전체 줄/바이트보다 작으면 시작 번호보다 하나 작은 값을 반환한다.
        assert_eq!(get_start_index(&TakeNum(1), 10), Some(0));
        assert_eq!(get_start_index(&TakeNum(2), 10), Some(1));
        assert_eq!(get_start_index(&TakeNum(3), 10), Some(2));

        // 시작 줄/바이트가 음수이고 전체보다 작으면 전체 - 시작에 해당하는 값을 반환한다.
        assert_eq!(get_start_index(&TakeNum(-1), 10), Some(9));
        assert_eq!(get_start_index(&TakeNum(-2), 10), Some(8));
        assert_eq!(get_start_index(&TakeNum(-3), 10), Some(7));

        // 시작 줄/바이트가 음수이고 전체보다 크면 전체 파일이 인쇄되도록 0을 반환한다.
        assert_eq!(get_start_index(&TakeNum(-20), 10), Some(0));
    }
}
