use std::{env, fs, path::PathBuf};

fn main() {
    let dist = PathBuf::from("web/dist");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    let paths = ["index.html", "ui-assets/app.js", "ui-assets/app.css"];
    let available = paths.iter().all(|path| dist.join(path).is_file());
    for (path, output) in paths
        .iter()
        .zip(["dashboard.html", "dashboard.js", "dashboard.css"])
    {
        let input = dist.join(path);
        println!("cargo:rerun-if-changed={}", input.display());
        let contents = if available {
            fs::read(input).expect("read dashboard asset")
        } else {
            Vec::new()
        };
        fs::write(out.join(output), contents).expect("write dashboard asset");
    }
}
