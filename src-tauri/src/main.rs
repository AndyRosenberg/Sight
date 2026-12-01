// A bundle path on the command line, so `sight app /repo` and a Finder
// double-click take the same route into the window.
fn main() {
    let start = std::env::args().nth(1).map(std::path::PathBuf::from);
    sight_app_lib::run(start);
}
