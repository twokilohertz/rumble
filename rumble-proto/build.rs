use std::{env, error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR should be set by Cargo"),
    );
    let proto_dir = manifest_dir.join("proto");
    let protos = [
        proto_dir.join("Mumble.proto"),
        proto_dir.join("MumbleUDP.proto"),
    ];

    for proto in &protos {
        println!("cargo:rerun-if-changed={}", proto.display());
    }

    prost_build::Config::new().compile_protos(&protos, &[proto_dir])?;
    Ok(())
}
