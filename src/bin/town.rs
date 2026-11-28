//! Run any town file: `gorodok-town FILE [--days N] [--seed S] [--transcript]`, or count
//! what happens over many runs: `gorodok-town FILE --census SEEDS [--days N]`.
use gorodok::kernel::run::{Reading, Sim};
use gorodok::kernel::Town;
use std::sync::Arc;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: gorodok-town FILE [--days N] [--seed S] [--transcript] [--census SEEDS]");
        std::process::exit(2);
    };
    let (mut days, mut seed, mut transcript, mut census) = (6u32, 1u64, false, 0u64);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--days" => days = args.next().and_then(|v| v.parse().ok()).expect("--days N"),
            "--seed" => seed = args.next().and_then(|v| v.parse().ok()).expect("--seed S"),
            "--transcript" => transcript = true,
            "--census" => census = args.next().and_then(|v| v.parse().ok()).expect("--census SEEDS"),
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    let town = Town::parse(&text).unwrap_or_else(|e| {
        eprintln!("{path}: {e}");
        std::process::exit(1);
    });
    let town = Arc::new(town);
    if census > 0 {
        let mut total = gorodok::kernel::run::Census::default();
        for seed in 1..=census {
            let mut sim = Sim::new(town.clone(), seed);
            sim.run(days);
            total += Reading { sim: &sim }.census();
        }
        println!("{}: seeds 1..={census}, {days} days each\n{total:#?}", town.name);
        return;
    }
    let mut sim = Sim::new(town, seed);
    sim.run(days);
    let reading = Reading { sim: &sim };
    if transcript {
        println!("{}\n", reading.transcript());
    }
    print!("{}", reading.report());
}
