use chrono::Local;
use slint::{Timer, TimerMode};
use std::time::Duration;
slint::include_modules!();

fn main() {
    let current_time = Local::now().format("%H:%M").to_string();
    let ui = Shell::new().unwrap();
    ui.set_clock(current_time.into());
    ui.set_battery_level(69);
    ui.set_battery_charging(true);
    ui.set_network(NetworkState::Wifi);

    ui.run().unwrap();
}
