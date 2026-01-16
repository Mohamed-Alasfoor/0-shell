use std::env;
use super::Action;

pub fn run(_argv: &[String]) -> Result<Action, String> {
    let p = env::current_dir().map_err(|e| format!("pwd: {}", e))?;
    println!("{}", p.display());
    Ok(Action::Continue)
}
