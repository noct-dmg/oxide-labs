slint::include_modules!();

fn main() {
    let ui = Shell::new().unwrap();
    ui.run().unwrap();
}
