fn make_name() -> String {
    // Return the owned String; ownership moves to the caller.
    String::from("  report.txt  ")
}

fn trimmed_name(name: &str) -> &str {
    // The returned view borrows the caller's bytes.
    name.trim()
}

fn main() {
    let name = make_name();
    let view = trimmed_name(&name);
    println!("{view}");
} // The owned String is dropped here.
