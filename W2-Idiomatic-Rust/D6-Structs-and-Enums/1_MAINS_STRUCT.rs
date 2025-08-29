/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    _1_struct_basics();
    _2_struct_default();
    _3_struct_book_new();
    _4_struct_tuple();
    _5_struct_private_fields();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

struct Event {
    name: String,
    date: String,
    location: String,
}

fn _1_struct_basics() {
    let event = Event {
        name: String::from("RustConf"),
        date: String::from("2025-09-10"),
        location: String::from("San Francisco"),
    };

    println!("Event: {}", event.name);
    println!("Date: {}", event.date);
    println!("Location: {}", event.location);
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[derive(Debug, Default)]
struct Character {
    name: String,
    health: u32,
    power: u32,
}

fn _2_struct_default() {
    let default_character = Character::default();
    println!("Default: {default_character:?}",);

    let hero = Character { name: String::from("Aria"), ..Default::default() };
    println!("Custom: {hero:?}");
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

pub struct Book {
    pub title: String,
    pub author: String,
    pub year: i32,
}

impl Book {
    pub fn new(title: &str, author: &str, year: i32) -> Self {
        Book { title: title.into(), author: author.into(), year }
    }

    pub fn open(&self) {
        println!("The book {} by {} is open and was published in {}.", self.title, self.author, self.year);
    }
}

fn _3_struct_book_new() {
    let modern_novel = Book::new("The Road", "Cormac McCarthy", 2006);
    let classic_novel = Book::new("Pride and Prejudice", "Jane Austen", 1813);

    classic_novel.open();
    modern_novel.open();

    let book = Book::new("Hamlet", "William Shakespeare", 1603);
    book.open();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

struct Color(u8, u8, u8);

fn _4_struct_tuple() {
    // Create a Color instance (Red, Green, Blue)
    let sky_blue = Color(135, 206, 235);

    println!("Red: {}", sky_blue.0);
    println!("Green: {}", sky_blue.1);
    println!("Blue: {}", sky_blue.2);
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

pub struct User {
    pub username: String,
    age: u8,
}

impl User {
    pub fn new(username: String, age: u8) -> Self {
        User { username, age }
    } // Public constructor

    pub fn get_age(&self) -> u8 {
        self.age
    } // Getter method for private field
}

fn _5_struct_private_fields() {
    let user = User::new(String::from("Alice"), 30);

    println!("Username: {}", user.username); // OK, public
    println!("Age: {}", user.get_age()); // OK, via method

    // println!("{}", user.age); // ❌ Error: field `age` is private
}
