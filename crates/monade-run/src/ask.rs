//! Direct recall of attributed observations at one time and context.

use crate::{Args, CliError};
use monade_core::relation::{Claim, Graph, Status, World};
use serde_json::json;
use std::io::Read;

pub(crate) fn run(args: &Args, infer: bool) -> Result<String, CliError> {
    let extra: &[&str] = if infer {
        &["evidence", "context", "at", "transitive", "fuel"]
    } else {
        &["evidence", "context", "at"]
    };
    args.only(extra, 3)?;
    let path = args.required("evidence")?;
    let time = args
        .required("at")?
        .parse::<i64>()
        .map_err(|_| CliError::Usage("--at requires an integer tick".into()))?;
    let context = args.required("context")?;
    let mut text = String::new();
    // Bound the file read independently of the parser's record count limit.
    let max_bytes = monade_core::relation::MAX_EVIDENCE_BYTES as u64;
    std::fs::File::open(path)
        .and_then(|f| f.take(max_bytes + 1).read_to_string(&mut text))
        .map_err(|e| CliError::Tool(format!("{path}: {e}")))?;
    if text.len() as u64 > max_bytes {
        return Err(CliError::Tool(format!(
            "evidence exceeds {max_bytes} bytes"
        )));
    }
    let graph = Graph::from_evidence_tsv(&text).map_err(CliError::Tool)?;
    let subject = &args.positional[0];
    let predicate = &args.positional[1];
    let object = &args.positional[2];
    let claim = Claim::binary(World::External, context, predicate, subject, object);
    if infer {
        use monade_core::reasoning::{reason, Rule};
        let rule = match args.flag("transitive") {
            Some(name) if name == predicate => Rule::Transitive,
            Some(_) => {
                return Err(CliError::Usage(
                    "--transitive must name the queried predicate".into(),
                ))
            }
            None => Rule::Direct,
        };
        let fuel = args
            .flag("fuel")
            .unwrap_or("4096")
            .parse::<usize>()
            .map_err(|_| CliError::Usage("--fuel requires a nonnegative integer".into()))?;
        let answer = reason(&graph, &claim, time, rule, fuel);
        return Ok(format!(
            "{}\n",
            json!({
                "method": "declared_rule_search", "status": answer.status.as_str(),
                "at":time, "context":context, "subject":subject,"predicate":predicate,"object":object,
                "transitive": args.flag("transitive"), "steps":answer.steps, "trace":answer.trace,
                "evidence":witnesses(&graph, answer.evidence)?,
                "proof_confidence":answer.confidence
            })
        ));
    }
    let result = graph.query(&claim, time);
    let status = match result.status() {
        Status::Supported => "supported",
        Status::Contradicted => "contradicted",
        Status::Conflicting => "conflicting",
        Status::Unknown => "unknown",
    };
    let rows = result.by_origin.into_values().flatten().map(|(row, _)| row);
    Ok(format!(
        "{}\n",
        json!({"method": "direct_observation", "status": status, "at": time,
        "context": context, "subject": subject, "predicate": predicate, "object": object,
        "evidence": witnesses(&graph, rows)?})
    ))
}

fn witnesses(
    graph: &Graph,
    rows: impl IntoIterator<Item = usize>,
) -> Result<Vec<serde_json::Value>, CliError> {
    rows.into_iter()
        .map(|row| {
            let (claim, attribution) = graph
                .witness(row)
                .ok_or_else(|| CliError::Tool("missing evidence witness".into()))?;
            Ok(
                json!({"row":row,"source":attribution.source,"positive":attribution.positive,
            "predicate":claim.predicate,"source_confidence":attribution.confidence}),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn replies_identify_conflict_and_abstain_on_role_reversal() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(file, "MONADE-EVIDENCE\t1").unwrap();
        writeln!(file, "observer\tobserved\t210\troom\tleft\ta\tb\t+\t1\t6").unwrap();
        writeln!(file, "peer\tobserved\t96\troom\tleft\ta\tb\t-\t3\t4").unwrap();
        let reply = |a, b, t| {
            let arguments = [
                a,
                "left",
                b,
                "--evidence",
                file.path().to_str().unwrap(),
                "--context",
                "room",
                "--at",
                t,
            ]
            .map(str::to_owned);
            let result = run(&Args::parse(&arguments).unwrap(), false).unwrap();
            serde_json::from_str::<serde_json::Value>(&result).unwrap()
        };
        assert_eq!(reply("a", "b", "2")["evidence"][0]["row"], 1);
        assert_eq!(reply("a", "b", "4")["status"], "conflicting");
        assert_eq!(reply("b", "a", "4")["status"], "unknown");
        assert_eq!(reply("a", "b", "7")["status"], "unknown");
    }
}
