//! Exercise the public reasoning interface with timed, explicitly scoped evidence.

use serde_json::Value;
use std::io::Write;
use std::process::Command;

#[test]
fn reasoning_requires_permission_and_returns_verifiable_witnesses() {
    let mut document = tempfile::NamedTempFile::new().unwrap();
    writeln!(document, "MONADE-EVIDENCE\t1").unwrap();
    writeln!(document, "eye\tobserved\t210\troom\tleft\ta\tb\t+\t1\t6").unwrap();
    writeln!(document, "peer\tobserved\t180\troom\tleft\tb\tc\t+\t1\t6").unwrap();
    let run = |tick: &str, extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_monade-run"))
            .args([
                "reason",
                "a",
                "left",
                "c",
                "--context",
                "room",
                "--at",
                tick,
                "--evidence",
            ])
            .arg(document.path())
            .args(extra)
            .output()
            .unwrap()
    };
    let reply = |tick: &str, extra: &[&str]| -> Value {
        let out = run(tick, extra);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    };
    assert_eq!(reply("2", &[])["status"], "unknown");
    let result = reply("2", &["--transitive", "left"]);
    assert_eq!(result["status"], "supported");
    assert_eq!(result["evidence"][0]["row"], 1);
    assert_eq!(result["evidence"][1]["row"], 2);
    assert_eq!(result["proof_confidence"], 180);
    let partial = reply("2", &["--transitive", "left", "--fuel", "1"]);
    assert_eq!(partial["status"], "partial");
    assert_eq!(partial["steps"], 1);
    assert_eq!(reply("7", &["--transitive", "left"])["status"], "unknown");
    assert!(!run("2", &["--transitive", "above"]).status.success());
}
