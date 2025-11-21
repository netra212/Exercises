use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MyCat {
    // TODO: This field exists but needs to be used correctly in fetch_cats
    pub url: String,
}

#[derive(Error, Clone, Debug)]
pub enum CatError {
    // TODO: Set the correct error message
    // Hint: It should be "Please request more than zero cats."
    #[error("")]
    NonZeroCats,
}

pub type CatCount = usize;
