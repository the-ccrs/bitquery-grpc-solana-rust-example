use std::path::PathBuf;

fn main() {
    let proto_files = collect_proto_files("solana");

    if proto_files.is_empty() {
        println!("cargo:warning=No .proto files found under solana/");
        return;
    }

    println!("cargo:rerun-if-changed=solana/");

    let include_dirs = [PathBuf::from(".")];

    tonic_build::configure()
        .build_server(true)
        .build_client(true)
        .compile_protos(
            &proto_files.iter().map(|p| p.as_path()).collect::<Vec<_>>(),
            &include_dirs.iter().map(|p| p.as_path()).collect::<Vec<_>>(),
        )
        .unwrap_or_else(|e| panic!("Failed to compile .proto files: {e}"));
}

fn collect_proto_files(dir: &str) -> Vec<PathBuf> {
    let mut protos = Vec::new();
    visit_dir(PathBuf::from(dir), &mut protos);
    protos.sort();
    protos
}

fn visit_dir(dir: PathBuf, protos: &mut Vec<PathBuf>) {
    let entries = match std::fs::read_dir(&dir) {
        Ok(e) => e,
        Err(err) => {
            println!(
                "cargo:warning=Could not read directory {}: {err}",
                dir.display()
            );
            return;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit_dir(path, protos);
        } else if path.extension().and_then(|e| e.to_str()) == Some("proto") {
            protos.push(path);
        }
    }
}
