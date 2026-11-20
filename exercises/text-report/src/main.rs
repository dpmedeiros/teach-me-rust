fn report(text: &str) {
    let len = text.len();
    println!("{text}: {len} bytes");
}

fn main() {
    let notes = String::from("notes.md");
    report(notes.as_str());
    report("README");
    println!("still owned: {notes}");
    report("");
    report("café");
}
