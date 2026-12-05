//! A text's HTML (md-rs's), the text a JSON string on stdin.
fn main() {
    let text: String = serde_json::from_reader(std::io::stdin()).unwrap();
    println!("{}", md::html::html(&text, &md::html::Opts::default()));
}
