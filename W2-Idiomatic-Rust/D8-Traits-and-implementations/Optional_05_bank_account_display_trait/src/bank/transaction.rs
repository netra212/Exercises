use std::fmt;
use std::time::SystemTime;

#[derive(Debug)]
pub struct Transaction {
    amount: i32,
    date: SystemTime,
}

impl Transaction {
    pub fn new(amount: i32) -> Self {
        Self {
            amount,
            date: SystemTime::now(),
        }
    }
}

impl fmt::Display for Transaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.amount)
    }
}
