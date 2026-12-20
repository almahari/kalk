use kalk_engine::Engine;

fn main() -> Result<(), String> {
    let mut engine = Engine::new(std::env::temp_dir().join("kalk-example"));
    engine.configure(include_str!("definitions.txt"), false)?;
    let text =
        "Weekly plan\nhours worked = 4\ninvoice(hours worked, 50)\n2 box in kg\ntoday + 3 days";
    for (line, answer) in text.lines().zip(engine.evaluate(text)) {
        println!("{line:<28} {}", answer?);
    }
    Ok(())
}
