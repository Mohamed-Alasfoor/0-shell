use std::fs;
use std::path::Path;
use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    let mut recursive = false;
    let mut targets: Vec<&str> = Vec::new();

    for a in argv.iter().skip(1) {
        if a == "-r" {
            recursive = true;
        } else {
            targets.push(a);
        }
    }

    if targets.is_empty() {
        return Err("rm: missing operand".into());
    }

    for t in targets {
        let p = Path::new(t);
        let md = match fs::symlink_metadata(p) {
            Ok(m) => m,
            Err(e) => return Err(format!("rm: {}: {}", t, e)),
        };

        if md.is_dir() {
            if !recursive {
                return Err(format!("rm: {}: is a directory (use -r)", t));
            }
            fs::remove_dir_all(p).map_err(|e| format!("rm: {}: {}", t, e))?;
        } else {
            fs::remove_file(p).map_err(|e| format!("rm: {}: {}", t, e))?;
        }
    }
    Ok(Action::Continue)
}
