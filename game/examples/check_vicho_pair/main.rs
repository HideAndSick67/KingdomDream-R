#[path = "_KD/audit.rs"]
mod audit;

fn main() -> Result<(), String> {
    audit::run()
}
