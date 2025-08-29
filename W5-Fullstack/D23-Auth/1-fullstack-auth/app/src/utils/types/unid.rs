use std::fmt::Display;
use std::marker::PhantomData;

use serde::{Deserialize, Deserializer, Serialize};
#[cfg(feature = "ssr")]
use sqlx::{
    Database, Type,
    decode::Decode,
    encode::Encode,
    error::BoxDynError,
    postgres::{PgHasArrayType, Postgres},
};
use uuid::Uuid;

use super::identifiable::Identifiable;

#[derive(Debug, Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Unid<Pk> {
    uuid: Uuid,
    entity_type: PhantomData<Pk>,
}

impl<Pk> AsRef<Uuid> for Unid<Pk> {
    fn as_ref(&self) -> &Uuid {
        &self.uuid
    }
}

impl<Pk> AsMut<Uuid> for Unid<Pk> {
    fn as_mut(&mut self) -> &mut Uuid {
        &mut self.uuid
    }
}

impl<Pk> From<Uuid> for Unid<Pk> {
    fn from(uuid: Uuid) -> Self {
        Self {
            uuid,
            entity_type: PhantomData,
        }
    }
}

impl<Pk> Unid<Pk> {
    /// Create a new Unid with a randomly generated UUID v4
    pub fn new() -> Self {
        Self {
            uuid: Uuid::new_v4(),
            entity_type: PhantomData,
        }
    }

    /// Check if this is a nil UUID
    pub fn is_nil(&self) -> bool {
        self.uuid.is_nil()
    }

    /// Create a nil Unid
    pub fn nil() -> Self {
        Self {
            uuid: Uuid::nil(),
            entity_type: PhantomData,
        }
    }

    /// Create a Unid from a string representation of a UUID
    pub fn from_string(s: &str) -> Result<Self, uuid::Error> {
        let uuid = Uuid::parse_str(s)?;
        Ok(Self {
            uuid,
            entity_type: PhantomData,
        })
    }

    pub fn to_uuid(self) -> Uuid {
        self.uuid
    }
}

impl<Pk> Display for Unid<Pk> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.uuid)
    }
}

impl<Pk> Serialize for Unid<Pk> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Uuid::serialize(&self.uuid, serializer)
    }
}

impl<'de, Pk> Deserialize<'de> for Unid<Pk> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Uuid::deserialize(deserializer).map(|uuid| uuid.into())
    }
}

impl<EPk> Identifiable for Unid<EPk> {
    type Pk = EPk;
    type Id = Uuid;

    fn id(&self) -> Self::Id {
        self.uuid
    }
}

impl<Pk> Default for Unid<Pk> {
    fn default() -> Self {
        Self::new()
    }
}
pub trait UnidVecExt<Pk> {
    fn to_uuids(self) -> Vec<Uuid>;

    fn contains_uuid(&self, uuid: Uuid) -> bool;
}

impl<Pk> UnidVecExt<Pk> for Vec<Unid<Pk>> {
    fn to_uuids(self) -> Vec<Uuid> {
        self.into_iter().map(|unid| unid.uuid).collect()
    }

    fn contains_uuid(&self, uuid: Uuid) -> bool {
        self.iter().any(|unid| *unid.as_ref() == uuid)
    }
}

// ==== SQLX support ====
#[cfg(feature = "ssr")]
impl<Pk> Type<Postgres> for Unid<Pk> {
    fn type_info() -> <Postgres as Database>::TypeInfo {
        <Uuid as Type<Postgres>>::type_info()
    }
}

#[cfg(feature = "ssr")]
impl<Pk> PgHasArrayType for Unid<Pk> {
    fn array_type_info() -> sqlx::postgres::PgTypeInfo {
        <Uuid as PgHasArrayType>::array_type_info()
    }
}

#[cfg(feature = "ssr")]
impl<'r, Pk> Decode<'r, Postgres> for Unid<Pk>
where
    Uuid: Decode<'r, Postgres>,
{
    fn decode(value: <Postgres as Database>::ValueRef<'r>) -> Result<Self, BoxDynError> {
        let uuid = <Uuid as Decode<'r, Postgres>>::decode(value)?;
        Ok(Unid {
            uuid,
            entity_type: PhantomData,
        })
    }
}

#[cfg(feature = "ssr")]
impl<'r, Pk> Encode<'r, Postgres> for Unid<Pk> {
    fn encode_by_ref(
        &self,
        buf: &mut <Postgres as Database>::ArgumentBuffer<'r>,
    ) -> Result<sqlx::encode::IsNull, BoxDynError> {
        let uuid = &self.uuid;
        <&Uuid as Encode<Postgres>>::encode(uuid, buf)
    }
}

/* ========================================================== */
/*                        🧪 TESTS 🧪                         */
/* ========================================================== */

#[cfg(test)]
mod tests {
    use super::*;

    // Test entity types for type safety testing
    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
    struct User;

    #[test]
    fn test_nil() {
        let nil_unid = Unid::<User>::nil();
        assert!(nil_unid.is_nil());
    }

    #[test]
    fn test_identifiable_trait() {
        let unid = Unid::<User>::new();
        assert_eq!(unid.id(), unid.uuid);
    }

    #[test]
    fn test_display() {
        let uuid_str = "550e8400-e29b-41d4-a716-446655440000";
        let unid = Unid::<User>::from_string(uuid_str).expect("Failed to parse UUID");
        assert_eq!(unid.to_string(), uuid_str);
    }

    #[test]
    fn test_ordering() {
        let unid1 = Unid::<User>::from_string("550e8400-e29b-41d4-a716-446655440000")
            .expect("Failed to parse UUID");
        let unid2 = Unid::<User>::from_string("550e8400-e29b-41d4-a716-446655440001")
            .expect("Failed to parse UUID");

        assert!(unid1 < unid2);
        assert!(unid2 > unid1);
    }

    #[test]
    fn test_unid_vec_ext_to_uuids_empty() {
        let empty_vec: Vec<Unid<User>> = Vec::new();
        let uuids = empty_vec.to_uuids();
        assert!(uuids.is_empty());
    }

    #[test]
    fn test_unid_vec_ext_to_uuids_single() {
        let uuid_str = "550e8400-e29b-41d4-a716-446655440000";
        let unid = Unid::<User>::from_string(uuid_str).expect("Failed to parse UUID");
        let vec = vec![unid];
        let uuids = vec.to_uuids();

        assert_eq!(uuids.len(), 1);
        assert_eq!(uuids[0].to_string(), uuid_str);
    }

    #[test]
    fn test_unid_vec_ext_to_uuids_multiple() {
        let uuid_str1 = "550e8400-e29b-41d4-a716-446655440000";
        let uuid_str2 = "550e8400-e29b-41d4-a716-446655440001";
        let uuid_str3 = "550e8400-e29b-41d4-a716-446655440002";

        let unid1 = Unid::<User>::from_string(uuid_str1).expect("Failed to parse UUID");
        let unid2 = Unid::<User>::from_string(uuid_str2).expect("Failed to parse UUID");
        let unid3 = Unid::<User>::from_string(uuid_str3).expect("Failed to parse UUID");

        let vec = vec![unid1, unid2, unid3];
        let uuids = vec.to_uuids();

        assert_eq!(uuids.len(), 3);
        assert_eq!(uuids[0].to_string(), uuid_str1);
        assert_eq!(uuids[1].to_string(), uuid_str2);
        assert_eq!(uuids[2].to_string(), uuid_str3);
    }

    #[test]
    fn test_unid_vec_ext_contains_uuid_empty() {
        let empty_vec: Vec<Unid<User>> = Vec::new();
        let test_uuid =
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").expect("Failed to parse UUID");

        assert!(!empty_vec.contains_uuid(test_uuid));
    }

    #[test]
    fn test_unid_vec_ext_contains_uuid_present() {
        let uuid_str1 = "550e8400-e29b-41d4-a716-446655440000";
        let uuid_str2 = "550e8400-e29b-41d4-a716-446655440001";

        let unid1 = Unid::<User>::from_string(uuid_str1).expect("Failed to parse UUID");
        let unid2 = Unid::<User>::from_string(uuid_str2).expect("Failed to parse UUID");

        let vec = vec![unid1, unid2];
        let test_uuid = Uuid::parse_str(uuid_str1).expect("Failed to parse UUID");

        assert!(vec.contains_uuid(test_uuid));
    }

    #[test]
    fn test_unid_vec_ext_contains_uuid_not_present() {
        let uuid_str1 = "550e8400-e29b-41d4-a716-446655440000";
        let uuid_str2 = "550e8400-e29b-41d4-a716-446655440001";
        let uuid_str3 = "550e8400-e29b-41d4-a716-446655440002";

        let unid1 = Unid::<User>::from_string(uuid_str1).expect("Failed to parse UUID");
        let unid2 = Unid::<User>::from_string(uuid_str2).expect("Failed to parse UUID");

        let vec = vec![unid1, unid2];
        let test_uuid = Uuid::parse_str(uuid_str3).expect("Failed to parse UUID");

        assert!(!vec.contains_uuid(test_uuid));
    }

    #[test]
    fn test_unid_vec_ext_contains_uuid_multiple_matches() {
        let uuid_str = "550e8400-e29b-41d4-a716-446655440000";

        let unid1 = Unid::<User>::from_string(uuid_str).expect("Failed to parse UUID");
        let unid2 = Unid::<User>::from_string(uuid_str).expect("Failed to parse UUID"); // Same UUID
        let unid3 = Unid::<User>::from_string("550e8400-e29b-41d4-a716-446655440001")
            .expect("Failed to parse UUID");

        let vec = vec![unid1, unid2, unid3];
        let test_uuid = Uuid::parse_str(uuid_str).expect("Failed to parse UUID");

        assert!(vec.contains_uuid(test_uuid));
    }

    #[test]
    fn test_unid_vec_ext_with_nil_uuid() {
        let nil_unid = Unid::<User>::nil();
        let regular_unid = Unid::<User>::from_string("550e8400-e29b-41d4-a716-446655440000")
            .expect("Failed to parse UUID");

        let vec = vec![nil_unid, regular_unid];
        let nil_uuid = Uuid::nil();

        assert!(vec.contains_uuid(nil_uuid));

        let uuids = vec.to_uuids();
        assert_eq!(uuids.len(), 2);
        assert_eq!(uuids[0], nil_uuid);
    }
}
