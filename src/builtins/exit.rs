use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    if argv.len() > 1 {
        return Err("exit: too many arguments".into());
    }
    Ok(Action::Exit(0))
}
