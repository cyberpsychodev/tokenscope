use tokenscope::Usage;
fn main() -> Result<(), String> {
    if tokenscope::compare::cli()? {
        return Ok(());
    }
    let plan = if let Some(p) = std::env::args_os().nth(1) {
        Usage::parse(&std::fs::read_to_string(p).map_err(|e| e.to_string())?)?
    } else {
        Usage::default()
    };
    println!("{}", plan.report());
    Ok(())
}
