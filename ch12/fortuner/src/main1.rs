use clap::{Arg, ArgAction, Command};

#[derive(Debug)]
pub struct Args {
    sources: Vec<String>,
    pattern: Option<String>,
    insensitive: bool,
    seed: Option<u64>,
}

fn get_args() -> Args {
    let matches = Command::new("fortuner")
        .version("0.1.0")
        .author("Ken Youens-Clark <kyclark@gmail.com>")
        .about("Rust version of `fortune`")
        .arg(
            Arg::new("sources")
                .value_name("FILE")
                .num_args(1..)
                .required(true)
                .help("Input files or directories"),
        )
        .arg(
            Arg::new("pattern")
                .value_name("PATTERN")
                .short('m')
                .long("pattern")
                .help("Pattern"),
        )
        .arg(
            Arg::new("insensitive")
                .short('i')
                .long("insensitive")
                .help("Case-insensitive pattern matching")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("seed")
                .value_name("SEED")
                .short('s')
                .long("seed")
                .value_parser(clap::value_parser!(u64))
                .help("Random seed"),
        )
        .get_matches();

    Args {
        sources: matches.get_many("sources").unwrap().cloned().collect(),
        seed: matches.get_one("seed").cloned(),
        pattern: matches.get_one("pattern").cloned(),
        insensitive: matches.get_flag("insensitive"),
    }
}

fn main() {
    let args = get_args();
    println!("{args:#?}");
}
