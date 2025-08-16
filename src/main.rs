mod checks;

fn main() {
    let battery = checks::check_battery();
    println!("battery: {:?}", battery.exists, battery.percent);
}
