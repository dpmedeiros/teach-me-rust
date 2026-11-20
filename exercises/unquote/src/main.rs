fn unquote(text: &str) -> &str {
    if text.len() == 0 {
        return "";
    }

    &text[1..(text.len()-1)]
}

fn main() {
    let report = String::from("\"report.txt\"");
    println!("unquoted: {}", unquote(&report));
    println!("original: {report}");
    println!("{}", unquote("\"\""));
    println!("{}", unquote("\"a\""));
    println!("{}", unquote("\"café\""));
    println!("{}", unquote("\"\"a\"\""));
}
