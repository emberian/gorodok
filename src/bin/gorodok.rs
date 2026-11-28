//! Inspect the station's starting population.
use gorodok::town::berezovka_residents;
fn main() {
    for resident in berezovka_residents() {
        println!("{} — {}", resident.name, resident.role);
    }
}
