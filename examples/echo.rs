use python_input::try_input;

fn main() -> std::io::Result<()> {
    while let Some(line) = try_input("> ")? {
        println!("{line}");
    }
    Ok(())
}
