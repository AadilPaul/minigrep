use minigrep::search;
use std::env;
use std::error::Error;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1)
    });

    if let Err(e) = run(config) {
        eprintln!("Application Error: {e}");
        process::exit(1);
    }
}

#[derive(Debug)]
struct Config {
    query: String,
    path: String,
    ignore_case: bool,
    match_whole: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("Incorrect number of args, expected at least 2");
        }
        // let flags = &args[1..args.len() - 2]; // either use this or flags.
        let mut flags = Vec::new();
        let mut match_whole = false;
        let mut ignore_case = false;
        let query = args[args.len() - 2].clone();
        let path = args[args.len() - 1].clone();
        for arg in args.iter().skip(1) {
            if arg.chars().nth(0) == Some('-') {
                flags.push(arg.clone());
            }
        }

        if flags.contains(&"i".into()) {
            ignore_case = true;
        }
        if flags.contains(&"w".into()) {
            match_whole = true;
        }

        Ok(Config {
            query,
            path,
            ignore_case,
            match_whole,
        })
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.path)?;
    let results = if config.ignore_case && config.match_whole {
        search(
            &config.query,
            &contents,
            config.ignore_case,
            config.match_whole,
        )
    } else if config.ignore_case {
        search(
            &config.query,
            &contents,
            config.ignore_case,
            config.match_whole,
        )
    } else if config.match_whole {
        search(
            &config.query,
            &contents,
            config.ignore_case,
            config.match_whole,
        )
    } else {
        search(
            &config.query,
            &contents,
            config.ignore_case,
            config.match_whole,
        )
    };
    for i in results {
        println!("{i}");
    }

    Ok(())
}
