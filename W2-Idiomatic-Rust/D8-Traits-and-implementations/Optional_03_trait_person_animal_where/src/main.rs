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

// TODO: Create a Person struct with two generic type parameters:
// - SafePet: must implement Animal + NotDangerous
// - DangerousPet: must implement Animal + Dangerous
// Fields: first_name: String, safe_pet: SafePet, dangerous_pet: DangerousPet
// Research: Generic structs with trait bounds using where clause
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
// Research: Unit-like structs in Rust
pub struct Dog {}
pub struct Cat {}
pub struct Bear {}
pub struct Tiger {}

/* ========================================================== */
/*                       🏹 TRAITS 🏹                         */
/* ========================================================== */

// TODO: Define an Animal trait with a default make_sound method
// that prints "The animal makes a sound"
// Research: Traits with default method implementations
pub trait Animal {
    fn make_sound(&self) {
        println!("The animal makes a sound");
    }
}

// TODO: Define marker traits NotDangerous and Dangerous (empty traits)
// Research: Marker traits in Rust
pub trait NotDangerous {}
pub trait Dangerous {}

/* ========================================================== */
/*                         🔬 IMPL 🔬                          */
/* ========================================================== */

// TODO: Implement Animal trait for Dog, Cat, Bear, and Tiger
// - Dog: "🐶 The dog barks [SAFE]"
// - Cat: "😺 The cat meows [SAFE]"
// - Bear: "🐻 The bear growls [DANGEROUS]"
// - Tiger: "🐅 The tiger roars [DANGEROUS]"
// Research: Overriding default trait methods
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Dog {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Cat {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Bear {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Animal for Tiger {}

// TODO: Implement NotDangerous marker trait for Dog and Cat
// Research: Implementing empty marker traits
#[cfg(not(all(feature = "solution", solution_exists)))]
impl NotDangerous for Dog {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl NotDangerous for Cat {}

// TODO: Implement Dangerous marker trait for Bear and Tiger
#[cfg(not(all(feature = "solution", solution_exists)))]
impl Dangerous for Bear {}

#[cfg(not(all(feature = "solution", solution_exists)))]
impl Dangerous for Tiger {}
