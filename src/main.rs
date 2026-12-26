use rhai::packages::Package;
use rhai::Engine;
use rhai_rand::RandomPackage;

fn main() {
    let mut engine = Engine::new();
    let random = RandomPackage::new();
    random.register_into_engine(&mut engine);
    engine.run(include_str!("app.rhai")).expect("Script error");
}
