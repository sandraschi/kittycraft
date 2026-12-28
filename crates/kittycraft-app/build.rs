use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = match env::var("CARGO_MANIFEST_DIR") {
        Ok(d) => PathBuf::from(d),
        Err(_) => return,
    };
    let breeds_dir = manifest_dir.join("../../assets/breeds");
    println!("cargo::rerun-if-changed={}", breeds_dir.display());

    let out_dir = match env::var("OUT_DIR") {
        Ok(d) => PathBuf::from(d),
        Err(_) => return,
    };
    let mut code = String::from(
        "pub fn embedded_cat_bytes(filename: &str) -> Option<&'static [u8]> {\n    match filename {\n",
    );

    if let Ok(entries) = fs::read_dir(&breeds_dir) {
        let mut files: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "jpg"))
            .collect();
        files.sort();
        for path in files {
            if let (Some(fname), Ok(abs)) = (
                path.file_name().and_then(|n| n.to_str()),
                path.canonicalize(),
            ) {
                let abs_str = abs.to_string_lossy().replace('\\', "/");
                let clean = abs_str.strip_prefix("//?/").unwrap_or(&abs_str);
                code.push_str(&format!(
                    "        {fname:?} => Some(include_bytes!({clean:?})),\n"
                ));
            }
        }
    }

    code.push_str("        _ => None,\n    }\n}\n");
    let _ = fs::write(out_dir.join("embedded_cats.rs"), code);
}
