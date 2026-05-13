mod setup;



pub fn main() {
    let pet_dog = Dog {};
    let pet_cat = Cat {};
    let pet_bear = Bear {};
    let pet_tiger = Tiger {};

    let p1 = Person {
        first_name: "Max".into(),
        safe_pet: pet_dog,
        dangerous_pet: pet_tiger,
    };
    let p2 = Person {
        first_name: "Lisa".into(),
        safe_pet: pet_cat,
        dangerous_pet: pet_bear,
    };

    p1.safe_pet.make_sound();
    p1.dangerous_pet.make_sound();

    p2.safe_pet.make_sound();
    p2.dangerous_pet.make_sound();
}

/* ========================================================== */
/*                        🧬 STRUCT 🧬                         */
/* ========================================================== */

// TODO: Create a Person struct with generic SafePet (Animal + NotDangerous) and DangerousPet (Animal + Dangerous)
struct Person<SafePet, DangerousPet>
where
    SafePet: Animal + NotDangerous,
    DangerousPet: Animal + Dangerous,
{
    first_name: String,
    safe_pet: SafePet,
    dangerous_pet: DangerousPet,
}

// TODO: Define empty structs for Dog, Cat, Bear, and Tiger
pub struct Dog {}
pub struct Cat {}
pub struct Bear {}
pub struct Tiger {}

/* ========================================================== */
/*                       🏹 TRAITS 🏹                         */
/* ========================================================== */

// TODO: Define an Animal trait with a default make_sound() that prints "The animal makes a sound"
pub trait Animal {
    fn make_sound(&self) {
        println!("The animal makes a sound");
    }
}

// TODO: Define marker traits NotDangerous and Dangerous (empty traits)
pub trait NotDangerous {}
pub trait Dangerous {}

/* ========================================================== */
/*                         🔬 IMPL 🔬                          */
/* ========================================================== */

// TODO: Implement Animal for Dog("🐶 The dog barks [SAFE]"), Cat, Bear("🐻 growls [DANGEROUS]"), Tiger
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Dog {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Cat {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Bear {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Tiger {}

// TODO: Implement NotDangerous marker trait for Dog and Cat
#[cfg(not(all(feature = "solution", solution_exists)))]
impl NotDangerous for Dog {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl NotDangerous for Cat {}

// TODO: Implement Dangerous marker trait for Bear and Tiger
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Dangerous for Bear {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Dangerous for Tiger {}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Person struct:
//   - Already defined with where clause — just add the three fields
//   - Look up: generic structs with where clauses
//
// Animal trait impls:
//   - Override make_sound() inside each impl block to print the unique sound
//   - Look up: overriding default trait methods, println!()
//
// NotDangerous / Dangerous marker traits:
//   - Empty impl block is all you need (e.g. impl NotDangerous for Dog {})
//   - Look up: marker traits, empty impl blocks
//
// Where clause:
//   - SafePet must implement both Animal + NotDangerous
//   - DangerousPet must implement both Animal + Dangerous
//   - Look up: where clause, multiple trait bounds
