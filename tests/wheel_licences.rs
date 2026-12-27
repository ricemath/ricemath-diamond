//! The wheel jobs of `.github/workflows/wheels.yml` stage the licence files before `maturin build`
//! and check the wheels before the upload. The tests read the workflow text (no network) and
//! refuse a copy in which a build step has no stage call, the stage call comes after the build,
//! or a wheel job uploads before the check. The accept test reads the real workflow.

use std::fs;
use std::path::Path;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

/// A line that starts a job (`  name:`) or a top-level key, so a new block begins there.
fn starts_job(line: &str) -> bool {
    (!line.starts_with(' ') && !line.is_empty())
        || (line.starts_with("  ") && !line.starts_with("   "))
}

/// Splits the workflow text into blocks: a block starts at a step (six spaces, a dash and a space)
/// or at a job line.
fn steps(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with("      - ") || starts_job(line) || out.is_empty() {
            out.push(String::new());
        }
        if let Some(step) = out.last_mut() {
            step.push_str(line);
            step.push('\n');
        }
    }
    out
}

/// Returns Err with the reason when a build step lacks a stage call before it, a wheel job
/// uploads a wheel before every build of the job has its check, or a job ends unchecked.
fn check_workflow(text: &str) -> Result<(), String> {
    let mut builds = 0usize;
    let mut checks = 0usize;
    for block in steps(text) {
        if block.lines().next().is_some_and(starts_job) {
            if builds > checks {
                return Err(format!(
                    "a wheel job has no call of {CHECK} for every build"
                ));
            }
            builds = 0;
            checks = 0;
        }
        if block.contains("maturin build") {
            let stage = block.find(STAGE);
            let build = block.find("maturin build");
            match (stage, build) {
                (Some(s), Some(b)) if s < b => {}
                _ => {
                    return Err(format!(
                        "a step runs maturin build without {STAGE} before it:\n{block}"
                    ));
                }
            }
            builds += 1;
        }
        if block.contains(CHECK) {
            checks += 1;
        }
        if block.contains("upload-artifact") && builds > checks {
            return Err(format!("a wheel job uploads before {CHECK} runs:\n{block}"));
        }
    }
    if builds > checks {
        return Err(format!(
            "a wheel job has no call of {CHECK} for every build"
        ));
    }
    Ok(())
}

fn workflow() -> Result<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml");
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[test]
fn every_build_step_stages_and_every_wheel_job_checks() -> Result<(), String> {
    let text = workflow()?;
    check_workflow(&text)?;
    if text.matches(STAGE).count() < 3 || text.matches(CHECK).count() < 3 {
        return Err("expected three stage calls and three check calls in wheels.yml".into());
    }
    Ok(())
}

#[test]
fn a_build_step_without_the_stage_call_is_refused() -> Result<(), String> {
    let text = workflow()?;
    let changed = text.replacen(&format!("bash {STAGE}\n"), "", 1);
    if changed == text {
        return Err("the mutation did not change the text".into());
    }
    match check_workflow(&changed) {
        Err(_) => Ok(()),
        Ok(()) => Err("a build step without the stage call was accepted".into()),
    }
}

#[test]
fn a_stage_call_after_the_build_is_refused() -> Result<(), String> {
    let text = workflow()?;
    let stage_line = format!("bash {STAGE}\n");
    let moved = text.replacen(&stage_line, "", 1);
    // Put the stage call of the Linux container step after its maturin build instead of before it.
    let after = moved.replacen(
        "\"$py/python\" -m maturin build --release --locked --out ../wheelhouse\n",
        &format!("\"$py/python\" -m maturin build --release --locked --out ../wheelhouse\n          {stage_line}"),
        1,
    );
    if after == text {
        return Err("the mutation did not change the text".into());
    }
    match check_workflow(&after) {
        Err(_) => Ok(()),
        Ok(()) => Err("a stage call after maturin build was accepted".into()),
    }
}

#[test]
fn a_wheel_job_without_the_check_is_refused() -> Result<(), String> {
    let text = workflow()?;
    let changed = text.replacen(&format!("python3 {CHECK} wheelhouse"), "true", 1);
    if changed == text {
        return Err("the mutation did not change the text".into());
    }
    match check_workflow(&changed) {
        Err(_) => Ok(()),
        Ok(()) => Err("a wheel job without the check was accepted".into()),
    }
}

#[test]
fn a_changed_copy_of_the_check_is_refused() -> Result<(), String> {
    let text = workflow()?;
    // Move the Linux check after its upload: the wheels would be uploaded unchecked, so the copy is refused.
    let check_step = "      - name: Check the wheel licences\n        if: matrix.image != ''\n        shell: bash\n        run: python3 tools/python/check_wheel_licences.py wheelhouse\n";
    let upload_step = "      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: wheels-${{ matrix.name }}\n          path: wheelhouse/*.whl\n";
    let moved = text.replacen(check_step, "", 1);
    let changed = moved.replacen(upload_step, &format!("{upload_step}{check_step}"), 1);
    if changed == text || !changed.contains(upload_step) {
        return Err("the mutation did not change the text".into());
    }
    match check_workflow(&changed) {
        Err(_) => Ok(()),
        Ok(()) => Err("a wheel job that uploads before its check was accepted".into()),
    }
}
