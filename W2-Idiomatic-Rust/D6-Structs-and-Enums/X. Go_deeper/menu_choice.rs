#[derive(Debug)]
enum MenuChoice {
    MainMenu,
    Start,
    Quit,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */


pub fn main() {
    let choice = get_choice("start");

    match choice {
        Ok(inner_choice) => print_choice(&inner_choice),
        Err(error) => println!("{}", error),
    }

    // With pick_choice
    let _ = pick_choice("main");
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn get_choice(input: &str) -> Result<MenuChoice, String> {
    match input {
        "main" => Ok(MenuChoice::MainMenu),
        "start" => Ok(MenuChoice::Start),
        "quit" => Ok(MenuChoice::Quit),
        _ => Err(String::from("Invalid choice")),
    }
}

fn print_choice(choice: &MenuChoice) {
    println!("You chose: {:?}", choice);
}

fn pick_choice(input: &str) -> Result<(), String> {
    let choice = get_choice(input)?; // 🤔
    print_choice(&choice);
    Ok(())
}
