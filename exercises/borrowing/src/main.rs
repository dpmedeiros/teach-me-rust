fn show(name: &str) {
    println!("{name}");
}

fn main() {
    let name = String::from("report.txt");
    show(&name);
    show("inline text");
    println!("still owned: {name}");
}
