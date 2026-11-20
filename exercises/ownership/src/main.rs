fn show(name: String) {
    println!("{name}");
}

fn main() {
    let name = String::from("report.txt");
    show(name);
    println!("{name}");
}
