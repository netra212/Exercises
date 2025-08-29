/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    _1_enum_basics();
    _2_enum_match_struct();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

enum Direction {
    North,
    South,
    East,
    West,
}

fn describe_direction(dir: Direction) {
    match dir {
        Direction::North => println!("Going North!"),
        Direction::South => println!("Going South!"),
        Direction::East => println!("Going East!"),
        Direction::West => println!("Going West!"),
    }
}

//
fn _1_enum_basics() {
    describe_direction(Direction::North);
    describe_direction(Direction::South);
    describe_direction(Direction::East);
    describe_direction(Direction::West);
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

enum TrafficLight {
    Red,
    Yellow,
    Green,
}

struct Car {
    light_seen: TrafficLight,
}

impl Car {
    fn react_to_light(&self) {
        match self.light_seen {
            TrafficLight::Red => println!("Car stops."),
            TrafficLight::Yellow => println!("Car slows down."),
            TrafficLight::Green => println!("Car goes!"),
        }
    }
}

fn _2_enum_match_struct() {
    let cars = vec![
        Car { light_seen: TrafficLight::Red },
        Car { light_seen: TrafficLight::Yellow },
        Car { light_seen: TrafficLight::Green },
    ];

    for car in cars {
        car.react_to_light();
    }
}
