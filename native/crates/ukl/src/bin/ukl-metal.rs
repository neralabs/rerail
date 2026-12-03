//! `ukl-metal TARGET FILE`: a UKL text's Metal source for `TARGET` (a Metal tier, `Target::named`: `apple7`, ...), as
//! the Metal front end takes it, to stdout: what a failed pipeline compiled, for `xcrun metal` to compile alone.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, target, file] = &args[..] else {
        eprintln!("usage: ukl-metal TARGET FILE");
        std::process::exit(2);
    };
    let target = rerail_ukl::Target::named(target).unwrap_or_else(|| panic!("no Metal target {target}"));
    let text = std::fs::read_to_string(file).expect("the UKL text");
    match rerail_ukl::metal_source(&target, "program.metal", &text) {
        Ok(s) => print!("{s}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
