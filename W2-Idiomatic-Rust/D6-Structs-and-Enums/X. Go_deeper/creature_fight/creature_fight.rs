mod creature_fight_models;

use creature_fight_models::Creature;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn main() {
    let mut mut_minautor = Creature::new("Minautor".into(), 8, 3);
    let mut mut_goblin = Creature::new("Goblin".into(), 2, 5);

    mut_minautor.print_status();
    mut_goblin.print_status();

    println!(
        "⚔️ ⚔️ ⚔️  {} is fighting {}... ⚔️ ⚔️ ⚔️ ",
        mut_minautor.name, mut_goblin.name
    );
    mut_minautor.fight_creature(&mut mut_goblin);

    mut_minautor.print_status();
    mut_goblin.print_status();
}
