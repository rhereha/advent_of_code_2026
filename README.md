# Advent of Code 2026 in Rust

Each day is a separate crate in a Cargo workspace.

## New day

```bash
cargo new day2
cp main.rs.example day2/src/main.rs
```

Then put the puzzle example in `day2/example.txt` and your input in `day2/input.txt`.

## Run

```bash
cd day2
cargo test                 # check against the example
cargo run                  # solve with input.txt
cargo run -- example.txt   # solve with another file
cargo run --release        # faster, for heavy puzzles
```

Puzzle inputs are not committed (see `.gitignore`).
