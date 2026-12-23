fn main() {
    if let Err(error) = legendario::run() {
        eprintln!("Legendário não abriu: {error}");
        std::process::exit(1);
    }
}
