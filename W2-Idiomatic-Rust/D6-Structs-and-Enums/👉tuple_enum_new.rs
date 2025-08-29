#[derive(Debug)]
#[allow(dead_code)]
enum VehicleColor {
    Silver,
    Blue,
    Red,
    Green,
    Yellow,
    Black,
    White,
}

#[derive(Debug)]
#[allow(dead_code)]
struct Vehicle {
    manufacturer: String,
    model: String,
    year: u32,
    color: VehicleColor,
}

#[allow(dead_code)]
#[derive(Debug)]
struct VehicleTuple(String, String, u32);

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn main() {
    let vehicle1 = new_vehicle("Toyota".into(), "Corolla".into(), 2021, VehicleColor::Blue);
    println!("vehicle 1️⃣ -> {:?}", vehicle1);

    let vehicle2 = new_vehicle("Honda".into(), "Civic".into(), 2020, VehicleColor::Red);
    println!("vehicle 2️⃣ -> {:?}", vehicle2);

    let vehicle_tuple = new_vehicle_tuple();
    println!("vehicle 🌷 -> {:?}", vehicle_tuple); // 💡 tuple enum
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

fn new_vehicle(manufacturer: String, model: String, year: u32, color: VehicleColor) -> Vehicle {
    Vehicle { manufacturer, model, year, color }
}

fn new_vehicle_tuple() -> VehicleTuple {
    VehicleTuple("Toyota".into(), "Corolla".into(), 2021)
}
