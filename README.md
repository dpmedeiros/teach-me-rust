# Teach Me Rust

A personal Rust course for an experienced C programmer, with lessons, independent implementation exercises, and learning notes. The aim is broad fluency in Rust and tools such as Cargo.

## Start here

Open the [course home](index.html) in your browser for the lessons, quick references, and roadmap. Every lesson includes one or two exercises to implement from scratch.

## Run the exercises

Exercise implementations are local files under `exercises/`, which Git ignores. They are not included in a fresh clone; create the packages as you work through the lessons. Each exercise is a Cargo package. To run packages already present locally, use these commands from the repository root:

```sh
cargo run --manifest-path exercises/text-report/Cargo.toml
cargo run --manifest-path exercises/unquote/Cargo.toml
cargo run --manifest-path exercises/borrowing/Cargo.toml
cargo run --manifest-path exercises/borrowing/Cargo.toml --example guard_in_caller
cargo run --manifest-path exercises/borrowing/Cargo.toml --example returned_borrow
```

The saved `ownership` exercise deliberately produces compiler error **E0382**, demonstrating use after an ownership move. Lesson 1 explains the experiment and how to restore its compiling form. Keep exercise source files locally when changing the course materials.

## Course records

- [MISSION.md](MISSION.md): learning goals and constraints.
- [NOTES.md](NOTES.md): curriculum, teaching preferences, and current progress.
- [RESOURCES.md](RESOURCES.md): primary readings, led by *The Rust Programming Language*.
- `learning-records/` holds local notes on demonstrated understanding and follow-up checks.

Cargo build output is excluded from version control through `.gitignore`.

## Add a lesson

Open your local clone in Codex with the Matt Pocock Skills plugin enabled. Type `$` in the chat composer and select `mattpocock-skills:teach`. [Install the plugin](https://github.com/mattpocock/skills#1-get-the-skills) · [Read the teach skill](https://github.com/mattpocock/skills/blob/main/skills/productivity/teach/SKILL.md)

> Continue the Rust course with one short lesson that builds on what I can already do. Give me an exercise to implement from scratch and show me how to check it with Cargo.

Ask the agent to read `MISSION.md` for the course goals and pick a primary reading from `RESOURCES.md`. Have it follow the existing lessons, reuse `assets/course.css`, and save the next numbered HTML lesson under `lessons/`. Link the new lesson from `index.html` and open the link in your browser.

Your progress stays local in `learning-records/`. In a fresh clone, tell the agent what you've already practiced so it can choose where to start.
