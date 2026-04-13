use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use crate::domain::book::book::Book;

pub type DbArcRwLock = Arc<RwLock<HashMap<i32, Book>>>;
