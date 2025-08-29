mod setup;

mod late_excuse;

use late_excuse::LateExcuse;

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


fn main() {
    let excuse1 = LateExcuse::new("Traffic was terrible", 3, 8, 12);
    let excuse2 = LateExcuse::new("My alarm didn't go off", 2, 5, 25);
    let excuse3 = LateExcuse::new("A llama stole my car keys", 9, 2, 1);

    println!("{}: {}", excuse1.text(), excuse1.effectiveness());
    println!("{}: {}", excuse2.text(), excuse2.effectiveness());
    println!("{}: {}", excuse3.text(), excuse3.effectiveness());

    println!("excuse1 > excuse2: {}", excuse1 > excuse2);
    println!("excuse2 == excuse3: {}", excuse2 == excuse3);

    let mut excuses = vec![excuse1, excuse2, excuse3];
    excuses.sort();

    for excuse in excuses {
        println!("{}: {}", excuse.text(), excuse.effectiveness());
    }
}
