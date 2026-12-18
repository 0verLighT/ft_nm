use std::env;
use std::io::Error;
use std::fs::File;
use std::process::ExitCode;
use memmap::MmapOptions;

fn process_file(path: &str) -> Result<(), Error> {
    let file = File::open(path)?;
    let mmemap = unsafe { MmapOptions::new().map(&file)? };
    // assert_eq!(b"# memmap", &mmemap[0..8]);
    println!("{:?}", &mmemap[..]);
    Ok(())
}
fn main() -> ExitCode {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        args.push("a.out".to_string());
    }
    let mut return_code = ExitCode::SUCCESS;
    for path in &args {
        if let Err(_e) = process_file(path) {
            eprintln!("{}", path);
            return_code = ExitCode::FAILURE;
        }
    }
    return_code
}
