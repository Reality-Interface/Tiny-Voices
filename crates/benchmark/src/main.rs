//! CLI entrypoint for running offline TinyASR speech benchmarks and printing JSON reports.

use benchmark::benchmark_audio_file;
use speech_engine::recommended_threads;
use std::path::PathBuf;
use tiny_voices_core::RecognitionMode;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut app_data_dir = PathBuf::from(".");
    let mut wav_path: Option<PathBuf> = None;
    let mut lang = String::from("en");
    let mut reference: Option<String> = None;
    let mut threads = recommended_threads();
    let mut mode = RecognitionMode::Accurate;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--data-dir" if i + 1 < args.len() => {
                app_data_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--wav" if i + 1 < args.len() => {
                wav_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--lang" if i + 1 < args.len() => {
                lang = args[i + 1].clone();
                i += 2;
            }
            "--ref" if i + 1 < args.len() => {
                reference = Some(args[i + 1].clone());
                i += 2;
            }
            "--threads" if i + 1 < args.len() => {
                threads = args[i + 1].parse().unwrap_or(threads);
                i += 2;
            }
            "--fast" => {
                mode = RecognitionMode::Fast;
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    let Some(wav) = wav_path else {
        eprintln!(
            "Usage: benchmark --data-dir <dir> --wav <audio> [--lang en] [--ref \"...\"] [--threads N] [--fast]"
        );
        std::process::exit(2);
    };

    match benchmark_audio_file(
        &app_data_dir,
        &wav,
        &lang,
        reference.as_deref(),
        mode,
        threads,
    ) {
        Ok(report) => {
            println!("{}", serde_json::to_string_pretty(&report).unwrap());
        }
        Err(err) => {
            eprintln!("Benchmark failed: {err}");
            std::process::exit(1);
        }
    }
}
