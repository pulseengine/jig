//! Every job in .github/workflows has its own time limit. Without one a
//! stalled download holds a job until GitHub's 6 hour cap (LS-3, H-10).
//! The control job-without-time-limit plants a job without a limit.

use std::fs;
use yaml_rust2::{Yaml, YamlLoader};

/// GitHub's cap is 360 minutes; a limit at the cap is no limit.
const MAX_MINUTES: i64 = 60;

/// The jobs in one workflow that run on a runner, and those among them
/// without a usable time limit. A job that calls one of this
/// repository's reusable workflows cannot carry timeout-minutes; the called
/// workflow's own jobs do. A call to another repository counts as unlimited:
/// its jobs are not visible here.
fn jobs_without_limit(workflow: &str) -> (usize, Vec<String>) {
    let docs = YamlLoader::load_from_str(workflow).expect("workflow is YAML");
    assert_eq!(docs.len(), 1, "one YAML document per workflow file");
    let jobs = docs[0]["jobs"].as_hash().expect("workflow has jobs");
    let mut seen = 0;
    let mut bad = Vec::new();
    for (name, job) in jobs {
        let name = name.as_str().expect("job name is a string");
        let local_call = job["uses"]
            .as_str()
            .is_some_and(|u| u.starts_with("./.github/workflows/"));
        if local_call && job["runs-on"].is_badvalue() {
            continue;
        }
        seen += 1;
        match &job["timeout-minutes"] {
            Yaml::Integer(n) if (1..=MAX_MINUTES).contains(n) => {}
            _ => bad.push(name.to_string()),
        }
    }
    (seen, bad)
}

// rivet: verifies REQ-035
#[test]
fn every_job_has_a_time_limit() {
    let mut bad = Vec::new();
    let mut release_jobs = 0;
    for entry in fs::read_dir(".github/workflows").unwrap() {
        let path = entry.unwrap().path();
        if !matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("yml" | "yaml")
        ) {
            continue;
        }
        let file = path.file_name().unwrap().to_str().unwrap().to_string();
        let (seen, missing) = jobs_without_limit(&fs::read_to_string(&path).unwrap());
        if file == "release.yml" {
            release_jobs = seen;
        }
        bad.extend(
            missing
                .into_iter()
                .map(|job| format!("{file}: job '{job}'")),
        );
    }
    assert!(release_jobs > 0, "no job found in release.yml");
    assert!(
        bad.is_empty(),
        "no timeout-minutes between 1 and {MAX_MINUTES}: {}",
        bad.join(", ")
    );
}

// rivet: verifies REQ-035
#[test]
fn a_job_without_a_usable_limit_is_found() {
    let wf = "jobs:\n  none:\n    runs-on: x\n  at-cap:\n    runs-on: x\n    timeout-minutes: 360\n  \
              expression:\n    runs-on: x\n    timeout-minutes: ${{ inputs.t }}\n  ok:\n    runs-on: x\n    \
              timeout-minutes: 10\n  call:\n    uses: ./.github/workflows/baseline.yml\n  remote:\n    uses: o/r/.github/workflows/w.yml@main\n";
    let (seen, bad) = jobs_without_limit(wf);
    assert_eq!(seen, 5);
    assert_eq!(bad, ["none", "at-cap", "expression", "remote"]);
}
