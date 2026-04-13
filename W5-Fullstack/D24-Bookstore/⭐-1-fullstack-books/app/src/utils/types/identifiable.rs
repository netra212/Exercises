use core::{fmt::Display, hash::Hash};

pub trait Identifiable {
    type Pk;
    type Id: Copy + Eq + Hash + Display;

    fn id(&self) -> Self::Id;
}
