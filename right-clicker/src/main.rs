use clicker_lib::{Clicker, Modifier, MouseButton};

fn main() {
    if let Err(e) = Clicker::new(MouseButton::Right)
        .modifiers([
            vec![Modifier::Ctrl],
            vec![Modifier::Shift],
            vec![Modifier::Ctrl, Modifier::Shift],
        ])
        .run()
    {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
