use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Trait for strongly-typed UUID-based identifiers
///
/// This trait provides a common interface for all entity primary key types
/// that are based on UUIDs. Implementors should be newtype wrappers around `Uuid`.
pub trait Unid:
    Clone
    + Copy
    + std::fmt::Debug
    + std::fmt::Display
    + PartialEq
    + Eq
    + std::hash::Hash
    + PartialOrd
    + Ord
    + Serialize
    + for<'de> Deserialize<'de>
    + From<Uuid>
    + Into<Uuid>
    + AsRef<Uuid>
    + Default
    + Send
    + Sync
    + 'static
{
    /// Create a new ID with a randomly generated UUID v4
    fn new() -> Self {
        Self::from(Uuid::new_v4())
    }

    /// Check if this is a nil UUID
    fn is_nil(&self) -> bool {
        self.as_ref().is_nil()
    }

    /// Create a nil ID
    fn nil() -> Self {
        Self::from(Uuid::nil())
    }

    /// Create an ID from a string representation of a UUID
    fn from_string(s: &str) -> Result<Self, uuid::Error> {
        let uuid = Uuid::parse_str(s)?;
        Ok(Self::from(uuid))
    }

    /// Get the inner UUID value
    fn to_uuid(self) -> Uuid {
        self.into()
    }

    /// Create a vector of IDs from a vector of UUIDs
    #[cfg(feature = "ssr")]
    fn vec_from_uuids(uuids: Vec<Uuid>) -> Vec<Self> {
        uuids.into_iter().map(Self::from).collect()
    }
}

/// Macro to implement Unid trait for newtype wrappers around Uuid
///
/// This macro generates all the necessary trait implementations for a type
/// to be used as a UUID-based identifier with full sqlx support.
///
/// # Example
/// ```
/// unid_newtype!(CompanyPk);
/// unid_newtype!(UserPk);
/// ```
#[macro_export]
macro_rules! unid_newtype {
    ($name:ident) => {
        #[derive(
            Copy,
            Clone,
            Debug,
            PartialEq,
            Eq,
            Hash,
            PartialOrd,
            Ord,
            ::serde::Serialize,
            ::serde::Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(::uuid::Uuid);

        impl $crate::utils::types::unid_access_control::Unid for $name {}

        impl Default for $name {
            fn default() -> Self {
                <Self as $crate::utils::types::unid_access_control::Unid>::new()
            }
        }

        impl From<::uuid::Uuid> for $name {
            fn from(uuid: ::uuid::Uuid) -> Self {
                Self(uuid)
            }
        }

        impl From<$name> for ::uuid::Uuid {
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl AsRef<::uuid::Uuid> for $name {
            fn as_ref(&self) -> &::uuid::Uuid {
                &self.0
            }
        }

        impl AsMut<::uuid::Uuid> for $name {
            fn as_mut(&mut self) -> &mut ::uuid::Uuid {
                &mut self.0
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl $crate::utils::types::identifiable::Identifiable for $name {
            type Pk = $name;
            type Id = ::uuid::Uuid;

            fn id(&self) -> Self::Id {
                self.0
            }
        }

        // ==== SQLX support ====
        #[cfg(feature = "ssr")]
        impl ::sqlx::Type<::sqlx::Postgres> for $name {
            fn type_info() -> <::sqlx::Postgres as ::sqlx::Database>::TypeInfo {
                <::uuid::Uuid as ::sqlx::Type<::sqlx::Postgres>>::type_info()
            }
        }

        #[cfg(feature = "ssr")]
        impl ::sqlx::postgres::PgHasArrayType for $name {
            fn array_type_info() -> ::sqlx::postgres::PgTypeInfo {
                <::uuid::Uuid as ::sqlx::postgres::PgHasArrayType>::array_type_info()
            }
        }

        #[cfg(feature = "ssr")]
        impl<'r> ::sqlx::Decode<'r, ::sqlx::Postgres> for $name {
            fn decode(
                value: <::sqlx::Postgres as ::sqlx::Database>::ValueRef<'r>,
            ) -> Result<Self, ::sqlx::error::BoxDynError> {
                let uuid = <::uuid::Uuid as ::sqlx::Decode<'r, ::sqlx::Postgres>>::decode(value)?;
                Ok($name(uuid))
            }
        }

        #[cfg(feature = "ssr")]
        impl<'r> ::sqlx::Encode<'r, ::sqlx::Postgres> for $name {
            fn encode_by_ref(
                &self,
                buf: &mut <::sqlx::Postgres as ::sqlx::Database>::ArgumentBuffer<'r>,
            ) -> Result<::sqlx::encode::IsNull, ::sqlx::error::BoxDynError> {
                <::uuid::Uuid as ::sqlx::Encode<::sqlx::Postgres>>::encode_by_ref(&self.0, buf)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::types::identifiable::Identifiable;

    // Generate test ID types
    unid_newtype!(TestUserPk);
    unid_newtype!(TestCompanyPk);

    #[test]
    fn test_nil() {
        let nil_unid = TestUserPk::nil();
        assert!(nil_unid.is_nil());
    }

    #[test]
    fn test_identifiable_trait() {
        let unid = TestUserPk::new();
        assert_eq!(unid.id(), unid.0);
    }

    #[test]
    fn test_display() {
        let uuid_str = "550e8400-e29b-41d4-a716-446655440000";
        let unid = TestUserPk::from_string(uuid_str).unwrap();
        assert_eq!(unid.to_string(), uuid_str);
    }

    #[test]
    fn test_ordering() {
        let unid1 = TestUserPk::from_string("550e8400-e29b-41d4-a716-446655440000").unwrap();
        let unid2 = TestUserPk::from_string("550e8400-e29b-41d4-a716-446655440001").unwrap();

        assert!(unid1 < unid2);
        assert!(unid2 > unid1);
    }

    #[test]
    fn test_type_safety() {
        let user_id = TestUserPk::new();
        let company_id = TestCompanyPk::new();

        // Different types - ensures type safety
        let _: TestUserPk = user_id;
        let _: TestCompanyPk = company_id;

        // But both can be converted to UUID
        let _user_uuid: Uuid = user_id.into();
        let _company_uuid: Uuid = company_id.into();
    }

    #[test]
    fn test_trait_bounds() {
        fn accept_any_unid<T: Unid>(id: T) -> Uuid {
            id.to_uuid()
        }

        let user_id = TestUserPk::new();
        let company_id = TestCompanyPk::new();

        let _uuid1 = accept_any_unid(user_id);
        let _uuid2 = accept_any_unid(company_id);
    }

    #[test]
    fn test_serialization() {
        let id = TestUserPk::new();
        let json = ::serde_json::to_string(&id).unwrap();
        let deserialized: TestUserPk = ::serde_json::from_str(&json).unwrap();
        assert_eq!(id, deserialized);
    }

    #[test]
    fn test_vec_from_uuids() {
        let uuids = vec![Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
        let ids = TestUserPk::vec_from_uuids(uuids.clone());

        assert_eq!(ids.len(), uuids.len());
        for (id, uuid) in ids.iter().zip(uuids.iter()) {
            assert_eq!(id.to_uuid(), *uuid);
        }
    }
}
