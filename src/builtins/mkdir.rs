use std::fs;
use std::path::Path;
use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    if argv.len() < 2 {
        return Err("mkdir: missing operand".into());
    }
    for arg in argv.iter().skip(1) {
        let p: &Path = Path::new(arg);
        if let Err(e) = fs::create_dir(p) {
            return Err(format!("mkdir: {}: {}", arg, e));
        }
    }
    Ok(Action::Continue)
}
