use super::Action;

pub fn run(argv: &[String]) -> Result<Action, String> {
    let out = argv.iter().skip(1).cloned().collect::<Vec<_>>().join(" ");
    println!("{}", out);
    Ok(Action::Continue)
}
