// https://www.youtube.com/watch?v=rQ_J9WH6CGk&list=WL&index=3&t=3021s (01:24:30 environ)

struct BankAccount {
    owner: String,
    balance: f64,
}

impl BankAccount {
    fn withdraw(&mut self, amount: f64) {
        println!("withdraw {amount} from account owned by {}", self.owner);
        self.balance -= amount;
    }

    fn check_balance(&self) {
        println!(
            "Account owned by {} has balance {}",
            self.owner, self.balance
        );
    }
}

pub fn main() {
    bank_account();
}


/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */


fn bank_account() {
    let mut account = BankAccount {
        owner: String::from("John Doe"),
        balance: 150.42,
    };
    // Immutable borrow to check the balance
    account.check_balance();

    // Mutable borrow to withdraw
    account.withdraw(44.6);

    // Immutable borrow to check the balance
    account.check_balance();
}
