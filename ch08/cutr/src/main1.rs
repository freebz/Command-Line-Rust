use clap::{Arg, ArgGroup, Command};

#[derive(Debug)]
struct Args {
    files: Vec<String>,
    delimiter: String,
    extract: ArgsExtract,
}

#[derive(Debug)]
struct ArgsExtract {
    fields: Option<String>,
    bytes: Option<String>,
    chars: Option<String>,
}

fn get_args() -> Args {
    let matches = Command::new("cutr")
        .version("0.1.0")
        .author("Ken Youens-Clark <kyclark@gmail.com>")
        .about("Rust version of `cut`")
        .arg(
            Arg::new("files")
                .value_name("FILES")
                .help("Input file(s)")
                .num_args(0..)
                .default_value("-"),
        )
        .arg(
            Arg::new("delimiter")
                .value_name("DELIMITER")
                .short('d')
                .long("delimiter")
                .help("Field delimiter")
                .default_value("\t"),
        )
        .arg(
            Arg::new("fields")
                .value_name("FIELDS")
                .short('f')
                .long("fields")
                .help("Selected fields"),
        )
        .arg(
            Arg::new("bytes")
                .value_name("BYTES")
                .short('b')
                .long("bytes")
                .help("Selected bytes"),
        )
        .arg(
            Arg::new("chars")
                .value_name("CHARS")
                .short('c')
                .long("chars")
                .help("Selected chars"),
        )
        .group(
            ArgGroup::new("extract")
                .args(["fields", "bytes", "chars"])
                .required(true)
                .multiple(false),
        )
        .get_matches();

    Args {
        files: matches.get_many("files").unwrap().cloned().collect(),
        delimiter: matches.get_one("delimiter").cloned().unwrap(),
        extract: ArgsExtract {
            fields: matches.get_one("fields").cloned(),
            bytes: matches.get_one("bytes").cloned(),
            chars: matches.get_one("chars").cloned(),
        },
    }
}

fn main() {
    let args = get_args();
    println!("{:#?}", args);
}
