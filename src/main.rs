// rs-cli-lab (joost-gro5): Personal setup and utility scripts.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
