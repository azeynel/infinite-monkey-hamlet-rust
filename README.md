# Infinite Monkey Theorem: Hamlet Experiment in Rust

A computational experiment inspired by the Infinite Monkey Theorem, implemented in Rust.

This project generates random sequences using an alphabet of 26 lowercase English letters and a space character. It divides the generated sequence into words, compares them with a dictionary derived from Shakespeare's *Hamlet*, and measures how often dictionary words and consecutive sequences of dictionary words appear.

The project includes both sequential and parallel implementations. The parallel implementation was used to generate and analyze **1 trillion random characters** on an Apple M1 Pro.

## 1. The Experimental Model

The experiment uses an alphabet of 27 equally likely symbols:

```text
abcdefghijklmnopqrstuvwxyz 
```

The alphabet consists of:

- 26 lowercase English letters
- 1 space character

A space separates consecutive words. Each generated character has a probability of \(1/27\) of being any particular symbol.

The generated text is compared against a dictionary containing **4,606 unique words** derived from Shakespeare's *Hamlet*.

The program records:

- Total number of generated characters
- Total number of words
- Number of unique dictionary words found
- Total number of dictionary word occurrences, including repetitions
- Matches grouped by word length
- Consecutive sequences of dictionary words

## 2. Random Character Generation

The program uses the `rand` crate to generate random bytes.

Instead of generating one character at a time, it processes two-byte values as 16-bit unsigned integers (`u16`).

Each value is decoded into three base-27 digits. These digits correspond to three characters from the alphabet.

This approach allows the program to generate three characters from a single accepted 16-bit value.

## 3. Uniform Sampling and Rejection Sampling

A 16-bit unsigned integer can represent 65,536 different values.

The experiment uses the threshold:

```text
59,049 = 3 × 27³
```

Only values smaller than 59,049 are accepted. Values at or above this threshold are rejected.

The accepted range contains exactly three representations of every possible three-character sequence. Consequently, every possible character triple has the same probability of being generated.

This rejection-sampling method avoids introducing bias into the character distribution.

The implementation also includes unit tests that verify the decoding distribution and the rejection threshold.

## 4. Sequential and Parallel Implementations

The project contains three executable programs:

- `main.rs`: Sequential implementation of the experiment.
- `parallel.rs`: Parallel implementation used for the main benchmarks.
- `parallel_demo.rs`: An optional demonstration program for smaller test runs and experimentation.

The parallel implementation uses the Rayon library to distribute independent chunks of random text across CPU threads.

**The demo program is optional. It is not required to run the main experiment or reproduce the benchmark results.**

## 5. Chunk Boundary Handling

Parallel processing introduces an important problem: a word can be split between two chunks.

Simply analyzing each chunk independently would produce incorrect word counts and could miss dictionary matches.

To prevent this, the parallel implementation preserves incomplete words at chunk boundaries.

It uses the following structures:

- `ChunkResult`: Stores the leading and trailing word fragments, the chunk's character count, and its internal analysis.
- `SequenceSummary`: Stores word matches, counts, and consecutive matching sequences.
- `SequenceBuilder`: Builds word sequences and maintains the information needed to merge them.

When chunks are combined, incomplete word fragments are reconstructed before dictionary matching.

Consecutive sequences of matching words are also merged across chunk boundaries. This ensures that parallel processing preserves the logical continuity of the generated text.

The test suite includes cases where words and matching sequences cross chunk boundaries.

## 6. Benchmark Environment

The benchmarks were performed on the following system:

| Component | Specification |
|---|---|
| Computer | MacBook Pro |
| Processor | Apple M1 Pro |
| CPU cores used | 8 |
| Memory | 16 GB |
| Programming language | Rust |
| Parallel processing | Rayon |
| Random number generation | rand |

The parallel implementation was configured to use 8 Rayon threads and a chunk size of 10,000,000 characters.

## 7. Benchmark Results

The following results were obtained using the parallel implementation:

| Generated characters | Number of chunks | Elapsed time |
|---:|---:|---:|
| 10,000,000,000 | 1,000 | 5.299 seconds |
| 100,000,000,000 | 10,000 | 52.463 seconds |
| 1,000,000,000,000 | 100,000 | 527.265 seconds |

The execution time scales approximately linearly with the number of generated characters.

## 8. Results of the 1 Trillion Character Experiment

The largest experiment generated and analyzed:

**1,000,000,000,000 random characters**

The results were:

| Measurement | Result |
|---|---:|
| Generated characters | 1,000,000,000,000 |
| Total number of words | 35,665,232,917 |
| Hamlet dictionary size | 4,606 |
| Unique matched words | 2,664 |
| Total matches, including repetitions | 193,195,951 |
| Elapsed time | 527.265 seconds |

The 2,664 unique matched words represent approximately 57.8% of the dictionary.

### Matches by Word Length

| Word length | Unique words found | Total occurrences |
|---:|---:|---:|
| 1 | 2 | 101,611,728 |
| 2 | 40 | 75,249,584 |
| 3 | 209 | 14,572,519 |
| 4 | 650 | 1,678,505 |
| 5 | 843 | 80,500 |
| 6 | 823 | 3,009 |
| 7 | 96 | 105 |
| 8 | 1 | 1 |

### Consecutive Matching Words

The experiment also identified consecutive sequences of dictionary words:

| Sequence length | Number of occurrences |
|---:|---:|
| 2 words | 1,033,971 |
| 3 words | 5,626 |
| 4 words | 27 |

The longest matching sequence contained four consecutive words:

```text
a i do i
```

No sequence of five or more consecutive dictionary words was found.

### Memory Usage

The 1 trillion character experiment was completed with the following resource usage:

| Measurement | Result |
|---|---:|
| Real time | 527.72 seconds |
| User time | 4,101.93 seconds |
| System time | 6.93 seconds |
| Maximum resident set size | 1,413,709,824 bytes |
| Peak memory footprint | 1,404,710,640 bytes |
| Swap usage | 0 |
| Page faults | 0 |

The experiment completed without using swap space.

## 9. How to Run

Make sure Rust and Cargo are installed.

Clone the repository:

```bash
git clone https://github.com/azeynel/infinite-monkey-hamlet-rust.git
cd infinite-monkey-hamlet-rust
```

Run the sequential implementation:

```bash
cargo run --release
```

Run the parallel implementation:

```bash
cargo run --release --bin parallel
```

**Note:** The parallel implementation is configured for 1 trillion characters by default. To change the experiment size, modify the `k` constant in `src/bin/parallel.rs`.

The sequential implementation has its own `k` constant in `src/main.rs`.

The dictionary file `hamlet-words.txt` must remain in the project root directory when running the programs.

## 10. Tests

Run the parallel implementation's unit tests:

```bash
cargo test --bin parallel
```

The tests cover:

- Uniform character decoding
- Rejection-sampling threshold
- Character decoding
- Exact character counting
- Chunk processing
- Words split across two or more chunks
- Consecutive matching sequences across chunk boundaries
- Non-matching words breaking consecutive sequences
- Consecutive spaces

These tests help verify that the parallel implementation preserves the experiment's statistical and structural requirements.

## 11. Project Structure

```text
infinite-monkey-hamlet-rust/
├── README.md
├── LICENSE
├── Cargo.toml
├── Cargo.lock
├── hamlet-words.txt
├── src/
│   ├── main.rs
│   └── bin/
│       ├── parallel.rs
│       └── parallel_demo.rs
├── results/
│   ├── benchmark-history.txt
│   ├── results-10-billion.txt
│   ├── results-100-billion.txt
│   └── results-1-trillion.txt
└── docs/
    └── methodology.md
```
## AI Assistance

ChatGPT (OpenAI) was used as an AI-assisted development tool throughout this project, particularly in the design, implementation, optimization, debugging, and testing of the parallel Rust implementation (`src/bin/parallel.rs`).

The project direction, experimental design, implementation decisions, code review, testing, and interpretation of results were carried out by the author in collaboration with ChatGPT.
## 12. License

This project is licensed under the MIT License. See the `LICENSE` file for details.