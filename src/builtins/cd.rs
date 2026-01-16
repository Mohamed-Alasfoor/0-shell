use std::env;
use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    let target = if argv.len() <= 1 || argv[1] == "~" {
        env::var("HOME").map_err(|_| "cd: HOME not set".to_string())?
    } else {
        argv[1].clone()
    };
    env::set_current_dir(&target).map_err(|e| format!("cd: {}: {}", target, e))?;
    Ok(Action::Continue)
}
