use anyhow::{anyhow, Result};
use clap::Parser;
use haversine_distance::data::HaversinePair;
use haversine_distance::json;
use haversine_distance::reference_haversine::{reference_haversine, EARTH_RADIUS};
use std::fs;
use haversine_distance::stopwatch::Stopwatch;

// Im on mac arm64
// ARMv8.2-A or ARMv8.5-A

/// Generates haversine data points.
#[derive(Parser, Debug)]
#[command(version, about = "Receives a json array with coordinates and calculates the haversine distance.", long_about = None)]
struct Args {
    #[arg(short, long)]
    coordinates: String,

    #[arg(short, long)]
    answers: String,
}

fn main() -> Result<()> {
    let mut stopwatch = Stopwatch::new(12);
    println!("stopwatch: {:?}", stopwatch);

    let args = Args::parse();
    stopwatch.add_stop(String::from("After cli args parsers using clap library"));

    let coordinates = json::parse_from_file(args.coordinates.as_str())?;
    stopwatch.add_stop(String::from("Load and parse json file"));

    let answers = read_answers_file(args.answers.as_str())?;
    stopwatch.add_stop(String::from("Load answers files"));

    let mut verification_statistic = 0.0;
    let mut i = 0;
    for raw_pair in coordinates.array_iter() {
        let haversine_pair = HaversinePair::from_json_value(raw_pair)?;
        let haversine = reference_haversine(haversine_pair.x0, haversine_pair.y0, haversine_pair.x1, haversine_pair.y1, EARTH_RADIUS);
        if !approx_eq(haversine, answers.distances[i], 1e-8) {
            println!("haversine distance mismatch in position: {i}");
            break
        }

        verification_statistic += haversine;
        i += 1;
    }
    stopwatch.add_stop(String::from("Calculate haversine distances"));

    verification_statistic = verification_statistic / (answers.distances.len() as f64).sqrt();
    println!("computed vs expected:");
    println!("verification statistic: {} vs {}", verification_statistic, answers.verification_statistic);

    stopwatch.report();

    Ok(())
}

struct Answers {
    distances: Vec<f64>,
    verification_statistic: f64
}

fn read_answers_file(path: &str) -> Result<Answers> {
    let bytes = fs::read(path)?;
    let (chunks, remainder) = bytes.as_chunks::<8>();

    if remainder.len() > 0 {
        return Err(anyhow!("Not a multiple of 8 bytes"));
    }

    let mut floats: Vec<f64> = chunks
        .iter()
        .map(|chunk| f64::from_be_bytes(*chunk))
        .collect();

    let verification_statistic = floats[floats.len() - 1];
    floats.truncate(floats.len() - 1);
    println!("new len {}", floats.len());
    Ok(Answers {
        distances: floats,
        verification_statistic,
    })
}

fn approx_eq(a: f64, b: f64, delta: f64) -> bool {
    (a - b).abs() < delta
}