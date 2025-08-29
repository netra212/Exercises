pub struct Creature {
    pub name: String,
    pub health: i32,
    pub max_health: i32,
    pub dmg: i32,
}

impl Creature {
    // 1. new
    pub fn new(name: String, max_health: i32, dmg: i32) -> Self {
        Creature {
            name,
            health: max_health,
            max_health,
            dmg,
        }
    }

    // 2. print_status
    pub fn print_status(&self) {
        if self.health <= 0 {
            println!("💀 {} is dead.", self.name);
        } else {
            println!(
                "👉 {} has {}/{} health and deals {} damage.",
                self.name, self.health, self.max_health, self.dmg
            );
        }
    }

    // 3. fight_creature
    pub fn fight_creature(&mut self, osef: &mut Creature) {
        self.health -= osef.dmg;
        osef.health -= self.dmg;
    }
}
