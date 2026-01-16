use std::result::Result;

pub enum Action {
    Continue,
    Exit(i32),
}

pub fn dispatch(argv: &[String]) -> Result<Action, String> {
    if argv.is_empty() {
        return Ok(Action::Continue);
    }
    match argv[0].as_str() {
        "exit"  => exit::run(argv),
        "echo"  => echo::run(argv),
        "pwd"   => pwd::run(argv),
        "cd"    => cd::run(argv),
        "mkdir" => mkdir::run(argv),
        "ls"    => ls::run(argv),
        "cat"   => cat::run(argv),
        "cp"    => cp::run(argv),
        "rm"    => rm::run(argv),
        "mv"    => mv::run(argv),
        other   => Err(format!("Command '{}' not found", other)),
    }
}
pub mod exit;
pub mod echo;
pub mod pwd;
pub mod cd;
pub mod mkdir;
pub mod ls;
pub mod cat;
pub mod cp;
pub mod rm;
pub mod mv;
