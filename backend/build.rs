//! Generates the typed ConnectRPC service from the checked-in descriptor set.
//!
//! The descriptor set is built from `proto/lavaup/live/v1/live.proto` with
//! `buf build --as-file-descriptor-set -o proto/live.binpb`. Keeping it in the
//! repository makes builds independent of `protoc`/`buf` on PATH and keeps
//! generated code out of the 200-line source limit.

fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-changed=proto/live.binpb");
    println!("cargo:rerun-if-changed=proto/lavaup/live/v1/live.proto");
    println!("cargo:rerun-if-changed=proto/lavaup/live/v1/live_events.proto");
    println!("cargo:rerun-if-changed=proto/lavaup/live/v1/live_doc.proto");
    println!("cargo:rerun-if-changed=proto/lavaup/live/v1/live_field.proto");
    if let Err(error) = connectrpc_build::Config::new()
        .descriptor_set("proto/live.binpb")
        .files(&[
            "lavaup/live/v1/live.proto",
            "lavaup/live/v1/live_events.proto",
            "lavaup/live/v1/live_doc.proto",
            "lavaup/live/v1/live_field.proto",
        ])
        .include_file("_connectrpc.rs")
        .compile()
    {
        panic!("live.proto code generation failed: {error}");
    }
}
