//! Entrada do programa.
fn main() {
    if let Err(error) = iolegenda::run() {
        eprintln!("io.legenda não abriu: {error}");
        std::process::exit(1);
    }
}
