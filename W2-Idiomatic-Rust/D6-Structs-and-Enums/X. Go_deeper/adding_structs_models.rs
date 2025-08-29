use chrono::NaiveDate;
use std::ops::Add;

pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub struct Marriage {
    pub husband: Person,
    pub wife: Person,
    pub location: String,
    pub date: NaiveDate,
}

impl Add for Person {
    type Output = Marriage;

    fn add(self, rhs: Self) -> Self::Output {
        let new_marriage = Marriage {
            husband: self,
            wife: rhs,
            location: "New York".into(),
            date: chrono::offset::Local::now().date_naive(),
        };

        new_marriage
    }
}

pub struct GroceryItem {
    pub name: String,
    pub price: f32,
}

pub struct GroceryBill {
    pub items: Vec<GroceryItem>,
    pub tax_rate: f32,
}

impl GroceryBill {
    pub fn calculate_total(&self) -> f32 {
        let items_total = self.items.iter().fold(0f32, |acc, item| acc + item.price);
        let tax_total = items_total * self.tax_rate / 100.0;

        items_total + tax_total
    }
}

impl Add<GroceryItem> for GroceryBill {
    type Output = Self;

    fn add(mut self, rhs: GroceryItem) -> Self::Output {
        self.items.push(rhs);
        self
    }
}
