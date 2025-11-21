// use std::io::{self, Write};

// use anyhow::Context;
// // use anyhow::{Context, Result};
use clap::Parser;
// // use log::{info, warn};

#[derive(Parser)]
struct Cli {
    content: String,
}

// fn answer() -> i32 {
//     42
// }

// fn find_matches(content: &str, pattern: &str, mut writer: impl std::io::Write) {
//     for line in content.lines() {
//         if line.contains(pattern) {
//             writeln!(writer, "{}", line).unwrap();
//         }
//     }
// }

// #[test]
// fn find_a_match() {
//     let mut result = Vec::new();
//     find_matches("lorem ipsum\ndolor dit amet", "lorem", &mut result);
//     assert_eq!(result, b"lorem ipsum\n");
// }

// #[test]
// fn check_answer_validity() {
//     assert_eq!(answer(), 42);
// }

fn main() {
    let args = Cli::parse();
    println!("{}", args.content);
}

// fn main() {
//     // let args = Cli::parse();

//     // let content = std::fs::read_to_string(&args.path)
//     //     .with_context(|| format!("could not read file `{}`", args.path.display()))?;

//     // for line in content.lines() {
//     //     if line.contains(&args.pattern) {
//     //         println!("{}", line);
//     //     }
//     // }

//     // let stdout = io::stdout();
//     // let mut handle = stdout.lock();
//     // writeln!(handle, "foo: {}", 42)?;

//     // Ok(())

//     // let pb = indicatif::ProgressBar::new(100);
//     // for i in 0..100 {
//     //     println!("hi");
//     //     pb.println(format!("[+] finished #{}", i));
//     //     pb.inc(1);
//     // }
//     // pb.finish_with_message("done");

//     // env_logger::init();
//     // info!("starting up");
//     // warn!("oops, nothing implemented!");
// }
