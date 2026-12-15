//! Native runner for local testing: `cargo run --example check -- [--mc 1.20.1] [--side server] <files...>`
//! or `cargo run --example check -- --crash latest.log [mods...]`.
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut mc = String::new();
    let mut side = String::new();
    let mut crash: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mc" => {
                mc = args.remove(i + 1);
                args.remove(i);
            }
            "--side" => {
                side = args.remove(i + 1);
                args.remove(i);
            }
            "--crash" => {
                crash = Some(args.remove(i + 1));
                args.remove(i);
            }
            _ => i += 1,
        }
    }
    let mut reports = vec![];
    for p in &args {
        let bytes = std::fs::read(p).expect("read");
        let name = std::path::Path::new(p)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        reports.push(doctor_core::jar::inspect(&name, bytes));
    }
    if let Some(c) = crash {
        let text = String::from_utf8_lossy(&std::fs::read(c).expect("read log")).to_string();
        let r = doctor_core::crash::analyze_crash(&text, &reports);
        println!("{}", serde_json::to_string_pretty(&r).unwrap());
        return;
    }
    let opts: doctor_core::analyze::Options =
        serde_json::from_value(serde_json::json!({"minecraft": mc, "side": side})).unwrap();
    let r = doctor_core::analyze::analyze(&reports, &opts);
    println!("{}", serde_json::to_string_pretty(&r).unwrap());
}
