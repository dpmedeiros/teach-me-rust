# Teach Me Rust

A personal Rust course for an experienced C programmer, with lessons, independent implementation exercises, and learning notes. The aim is broad fluency in Rust and tools such as Cargo.

## Start here

Open the HTML lessons in a browser from your local checkout:

1. [Follow a string through a call](lessons/0001-follow-a-string-through-a-call.html)
2. [Borrow a string for a call](lessons/0002-borrow-a-string-for-a-call.html)

Keep the [first-steps reference](reference/rust-first-steps.html) handy. Every lesson includes exercises to implement from scratch.

## Run the exercises

Each directory under `exercises/` is a separate Cargo package. From the repository root:

```sh
cargo run --manifest-path exercises/text-report/Cargo.toml
cargo run --manifest-path exercises/unquote/Cargo.toml
cargo run --manifest-path exercises/borrowing/Cargo.toml
cargo run --manifest-path exercises/borrowing/Cargo.toml --example guard_in_caller
cargo run --manifest-path exercises/borrowing/Cargo.toml --example returned_borrow
```

The saved `ownership` exercise deliberately produces compiler error **E0382**, demonstrating use after an ownership move. Lesson 1 explains the experiment and how to restore its compiling form. Exercise source files preserve the learner's work.

## Course records

- [MISSION.md](MISSION.md): learning goals and constraints.
- [NOTES.md](NOTES.md): curriculum, teaching preferences, and current progress.
- [RESOURCES.md](RESOURCES.md): primary readings, led by *The Rust Programming Language*.
- [learning-records/](learning-records/): demonstrated understanding and follow-up checks.

Cargo build output is excluded from version control through `.gitignore`.
