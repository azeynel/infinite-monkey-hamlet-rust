use rand::RngExt;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::time::Instant;

fn finish_run(
    current_run: &mut Vec<String>,
    run_counts: &mut HashMap<usize, u64>,
    long_runs: &mut Vec<Vec<String>>,
    longest_run: &mut Vec<String>,
) {
    let len = current_run.len();

    if len >= 2 {
        *run_counts.entry(len).or_insert(0) += 1;

        if len >= 4 {
            long_runs.push(current_run.clone());
        }

        if len > longest_run.len() {
            *longest_run = current_run.clone();
        }
    }

    current_run.clear();
}

fn process_word(
    word: &str,
    dictionary: &HashSet<String>,
    match_counts: &mut HashMap<String, u64>,
    current_run: &mut Vec<String>,
    run_counts: &mut HashMap<usize, u64>,
    long_runs: &mut Vec<Vec<String>>,
    longest_run: &mut Vec<String>,
    total_words: &mut u64,
) {
    *total_words += 1;

    if dictionary.contains(word) {
        if let Some(count) = match_counts.get_mut(word) {
            *count += 1;
        } else {
            match_counts.insert(word.to_string(), 1);
        }

        current_run.push(word.to_string());
    } else {
        finish_run(current_run, run_counts, long_runs, longest_run);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Rayon thread count: {}", rayon::current_num_threads());
    let alphabet = b"abcdefghijklmnopqrstuvwxyz ";
    let mut rng = rand::rng();

    let k: u64 = 10_000_000_000;

    // Load Hamlet dictionary
    let dictionary_text = fs::read_to_string("hamlet-words.txt")?;

    let dictionary: HashSet<String> = dictionary_text
        .lines()
        .map(|word| word.trim().to_string())
        .filter(|word| !word.is_empty())
        .collect();
    let start = Instant::now();
    // Statistics
    let mut match_counts: HashMap<String, u64> = HashMap::new();
    let mut total_words: u64 = 0;

    let mut current_word = String::new();
    let mut current_run: Vec<String> = Vec::new();

    let mut run_counts: HashMap<usize, u64> = HashMap::new();
    let mut long_runs: Vec<Vec<String>> = Vec::new();
    let mut longest_run: Vec<String> = Vec::new();

    // Generate and process three characters at a time
    let mut buffer = [0u8; 65536];
    let mut generated = 0u64;

    while generated < k {
        rng.fill(&mut buffer);

        for pair in buffer.chunks_exact(2) {
            let value = u16::from_le_bytes([pair[0], pair[1]]);

            if value < 59049 {
                let mut number = value as usize;

                for _ in 0..3 {
                    if generated == k {
                        break;
                    }

                    let index = number % 27;
                    number /= 27;

                    let ch = alphabet[index] as char;
                    generated += 1;

                    if ch == ' ' {
                        if !current_word.is_empty() {
                            process_word(
                                &current_word,
                                &dictionary,
                                &mut match_counts,
                                &mut current_run,
                                &mut run_counts,
                                &mut long_runs,
                                &mut longest_run,
                                &mut total_words,
                            );
                            current_word.clear();
                        }
                    } else {
                        current_word.push(ch);
                    }
                }
            }

            if generated == k {
                break;
            }
        }
    }

    // Process final word if it does not end with a space
    if !current_word.is_empty() {
        process_word(
            &current_word,
            &dictionary,
            &mut match_counts,
            &mut current_run,
            &mut run_counts,
            &mut long_runs,
            &mut longest_run,
            &mut total_words,
        );
    }
    // Finish the final run
    finish_run(
        &mut current_run,
        &mut run_counts,
        &mut long_runs,
        &mut longest_run,
    );

    // General results
    let unique_matches = match_counts.len();
    let total_matches: u64 = match_counts.values().sum();

    println!();
    println!("Generated characters (k): {}", k);
    println!("Total number of words: {}", total_words);
    println!("Hamlet dictionary size: {}", dictionary.len());
    println!("Unique matched words: {}", unique_matches);
    println!("Total matches (including repetitions): {}", total_matches);

    // Group matches by word length
    let mut by_length: HashMap<usize, (usize, u64)> = HashMap::new();

    for (word, count) in &match_counts {
        let entry = by_length.entry(word.len()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += count;
    }

    println!("\nMatches by word length:");

    let mut lengths: Vec<usize> = by_length.keys().copied().collect();
    lengths.sort_unstable();

    for len in lengths {
        let (unique, total) = by_length[&len];

        println!(
            "{} letters: {} unique words, {} total matches",
            len, unique, total
        );
    }

    // Run counts
    println!("\nRun counts by length:");

    let mut run_lengths: Vec<usize> = run_counts.keys().copied().collect();
    run_lengths.sort_unstable();

    for len in run_lengths {
        println!("{}-word runs: {}", len, run_counts[&len]);
    }

    // Runs of four or more words
    println!("\nRuns of four or more words:");

    if long_runs.is_empty() {
        println!("No runs of four or more words found.");
    } else {
        for run in &long_runs {
            println!("{} words: {}", run.len(), run.join(" "));
        }
    }

    println!("Total runs of four or more words: {}", long_runs.len());

    // Longest run
    println!("\nLongest run:");

    if longest_run.is_empty() {
        println!("No run of two or more consecutive words found.");
    } else {
        println!("Length: {} words", longest_run.len());
        println!("{}", longest_run.join(" "));
    }

    let elapsed = start.elapsed();
    println!("\nElapsed time: {:.3?}", elapsed);

    Ok(())
}
