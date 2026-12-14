//! Exercise the real load and publication paths without changing the parent environment.
use std::{fs, process::Command};

#[test]
fn aggregate_index_limit_is_atomic_and_override_is_local() {
    let temp = tempfile::tempdir().unwrap();
    let mind = temp.path().join("mind");
    let file = temp.path().join("sample.txt");
    fs::write(&file, "small training work").unwrap();
    let run = |operation: &str, limit: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_monade-run"));
        if operation == "read" {
            cmd.arg(operation).arg(&file);
        } else {
            cmd.arg(operation);
        }
        cmd.arg("--mind")
            .arg(&mind)
            .env("MONADE_INDEX_LOAD_BYTES", limit)
            .output()
            .unwrap()
    };
    assert!(run("read", "268435456").status.success());
    let pointer = mind.join("current.txt");
    let current = fs::read_to_string(&pointer).unwrap();
    let manifest = fs::read_to_string(mind.join(current.trim()).join("manifest.txt")).unwrap();
    let bytes = manifest.lines().filter(|l| l.starts_with("page ")).count() * 32;
    assert!(run("stats", &bytes.to_string()).status.success());
    for limit in [
        "0",
        "bogus",
        "18446744073709551616",
        &(bytes - 1).to_string(),
    ] {
        let out = run("read", limit);
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stderr).contains("MONADE_INDEX_LOAD_BYTES"));
        assert_eq!(fs::read_to_string(&pointer).unwrap(), current);
    }
    // The old index fits. A larger pending generation would not be readable
    // under this allowance and must never become current.
    let larger: String = (0..4096).map(|id| format!("w{id} ")).collect();
    fs::write(&file, larger).unwrap();
    let out = run("read", &bytes.to_string());
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("MONADE_INDEX_LOAD_BYTES"));
    assert_eq!(fs::read_to_string(&pointer).unwrap(), current);
    assert!(run("stats", &bytes.to_string()).status.success());
    assert!(run("read", "268435456").status.success());
    assert_ne!(fs::read_to_string(&pointer).unwrap(), current);
}
