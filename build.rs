use std::fs;
use std::path::Path;

fn main() {
    let icons_dir = Path::new("assets/icons");
    println!("cargo:rerun-if-changed=assets/icons");
    let mut entries: Vec<(String, String)> = vec![];
    if let Ok(read_dir) = fs::read_dir(icons_dir) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("svg") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    let abs = fs::canonicalize(&path).unwrap_or(path.clone());
                    entries.push((
                        format!("icons/{stem}.svg"),
                        abs.to_string_lossy().replace('\\', "/"),
                    ));
                }
            }
        }
    }
    entries.sort();
    let mut out = String::from(
        "fn embedded_asset(path: &str) -> Option<&'static [u8]> {\n    match path {\n",
    );
    for (asset_path, abs) in entries {
        out.push_str(&format!(
            "        {:?} => Some(include_bytes!({:?})),\n",
            asset_path, abs
        ));
    }
    out.push_str("        _ => None,\n    }\n}\n");
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    fs::write(Path::new(&out_dir).join("embedded_icons.rs"), out).expect("write embedded icons");
    println!("cargo:rerun-if-changed=assets/fonts");
}
