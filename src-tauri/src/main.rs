// A bundle path and optional feature id on the command line, so `sight app
// /repo --feature ID` and a Finder double-click take the same route into the
// window.
fn main() {
    let mut start = None;
    let mut feature = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--feature" => {
                feature = args.next();
            }
            _ if start.is_none() => start = Some(std::path::PathBuf::from(arg)),
            _ => {}
        }
    }
    sight_app_lib::run(start, feature);
}
