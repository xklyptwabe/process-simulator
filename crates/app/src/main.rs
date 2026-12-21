use std::io::BufRead;

use process_simulator_core::{KnownGame, Simulator};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stub_root = std::env::temp_dir().join("process-simulator");
    let mut simulator = Simulator::new(&stub_root);
    simulator.clean_up_leftovers()?;
    let game = KnownGame::new("Tracer Game", "tracer-game.exe");

    let id = simulator.start_session(&game)?;
    println!(
        "Running {} from {}. Press Enter to stop.",
        game.name(),
        stub_root.display()
    );
    std::io::stdin().lock().lines().next();
    simulator.stop_session(id)?;
    Ok(())
}
