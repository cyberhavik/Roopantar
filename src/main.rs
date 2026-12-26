use std::{env, io::{self, Write}, path::Path};
use roopantar::*;

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let view = match args.first().and_then(|s| s.to_str()).unwrap_or("status") {
        "tasks" => processes(),
        "network" => network(),
        "status" => status(),
        "files" if args.len() == 2 => files(Path::new(&args[1]), &|| false),
        "search" if args.len() == 3 => scan(Path::new(&args[1]), Some(&args[2].to_string_lossy()), &|| false),
        "large" if args.len() == 2 => scan(Path::new(&args[1]), None, &|| false),
        _ => {
            eprintln!("Usage: roopantar status | tasks | network | files DIR | search DIR TEXT | large DIR");
            std::process::exit(2)
        }
    }?;
    let mut out = io::stdout().lock();
    for (file, path) in view.files {
        writeln!(out, "{}{}", clean(&path.to_string_lossy()), if file { "" } else { "/" })?;
    }
    out.write_all(view.text.as_bytes())?;
    if !view.note.is_empty() { eprintln!("{}", view.note); }
    Ok(())
}
