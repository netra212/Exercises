use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::errors::app_error::AppError;
use crate::domain::auth::_users::permission::Permission;
use crate::domain::auth::_users::pk::UserPk;
use crate::domain::auth::_users::role::{Role, RoleAccess};
use crate::utils::types::identifiable::Identifiable;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct User {
    pub unid: UserPk,
    pub created: OffsetDateTime,
    pub first_name: String,
    pub last_name: String,
    pub last_password_change: OffsetDateTime,
    pub email: String,
    pub password: String,
    pub roles: HashSet<RoleAccess>,
}

impl Default for User {
    fn default() -> Self {
        Self {
            unid: Uuid::new_v4().into(),
            created: OffsetDateTime::UNIX_EPOCH,
            first_name: String::new(),
            last_name: String::new(),
            last_password_change: OffsetDateTime::UNIX_EPOCH,
            email: String::new(),
            password: String::new(),
            roles: HashSet::new(),
        }
    }
}

impl User {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn has_all_roles(&self, roles: &[Role]) -> bool {
        roles.iter().all(|role| {
            self.roles
                .iter()
                .any(|current_role_access| current_role_access.role == *role)
        })
    }

    pub fn has_any_role(&self, roles: &[Role]) -> bool {
        self.roles
            .iter()
            .any(|role_access| roles.contains(&role_access.role))
    }

    pub fn has_permission<P>(&self, permission: &P) -> bool
    where
        P: Permission,
    {
        permission.has_permission(self)
    }

    pub fn has_any_permission<I, P>(&self, permissions: I) -> bool
    where
        I: IntoIterator<Item = P>,
        P: Permission,
    {
        permissions
            .into_iter()
            .any(|permission| permission.has_permission(self))
    }

    pub fn check_permission<P>(&self, permission: &P) -> Result<(), AppError>
    where
        P: Permission,
    {
        permission.check_permission(self)
    }
}

impl Identifiable for User {
    type Pk = UserPk;
    type Id = UserPk;

    fn id(&self) -> Self::Id {
        self.unid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::auth::_users::permission::ConstantPermissions;

    #[test]
    fn test_has_all_roles() {
        // Create a user with specific roles
        let mut user = User::default();
        user.roles.insert(RoleAccess {
            role: Role::RegularUser,
        });
        user.roles.insert(RoleAccess { role: Role::Staff });

        assert!(user.has_all_roles(&[Role::RegularUser, Role::Staff]));
        assert!(user.has_all_roles(&[Role::RegularUser]));
        assert!(user.has_all_roles(&[Role::Staff]));

        assert!(user.has_all_roles(&[]));

        // Test when user doesn't have any of the specified roles
        assert!(!user.has_all_roles(&[Role::Root, Role::Admin]));
        assert!(!user.has_all_roles(&[Role::Root]));

        // Test with a user having no roles
        let empty_user = User::default();
        assert!(empty_user.has_all_roles(&[]));
        assert!(!empty_user.has_all_roles(&[Role::RegularUser, Role::Staff]));
    }

    #[test]
    fn test_has_any_role() {
        // Create a user with specific roles
        let mut user = User::default();
        user.roles.insert(RoleAccess {
            role: Role::RegularUser,
        });
        user.roles.insert(RoleAccess { role: Role::Staff });

        // Test when user has at least one of the specified roles
        assert!(user.has_any_role(&[Role::RegularUser, Role::Admin]));
        assert!(user.has_any_role(&[Role::Staff]));

        // Test when user doesn't have any of the specified roles
        assert!(!user.has_any_role(&[Role::Root, Role::Admin]));
        assert!(!user.has_any_role(&[Role::Root]));

        // Test with empty array of roles
        assert!(!user.has_any_role(&[]));

        // Test with a user having no roles
        let empty_user = User::default();
        assert!(!empty_user.has_any_role(&[Role::RegularUser, Role::Staff]));

        //Test user with no roles trying to access action which requires no role:
        assert!(!empty_user.has_any_role(&[]));
    }

    #[test]
    fn test_has_any_permission() {
        // Create a user with specific roles
        let mut user = User::default();
        user.roles.insert(RoleAccess {
            role: Role::RegularUser,
        });
        user.roles.insert(RoleAccess { role: Role::Staff });

        // Create test permissions
        let always_allowed = ConstantPermissions::AlwaysAllowed;
        let never_allowed = ConstantPermissions::Computed(std::sync::Arc::new(|_| false));
        let role_based_allowed = ConstantPermissions::Computed(std::sync::Arc::new(|user| {
            user.has_any_role(&[Role::RegularUser])
        }));
        let role_based_denied = ConstantPermissions::Computed(std::sync::Arc::new(|user| {
            user.has_any_role(&[Role::Root])
        }));

        // Test with vector of permissions - user should have at least one
        assert!(user.has_any_permission(vec![always_allowed.clone(), never_allowed.clone()]));
        assert!(user.has_any_permission(vec![role_based_allowed.clone(), never_allowed.clone()]));
        assert!(!user.has_any_permission(vec![never_allowed.clone(), role_based_denied.clone()]));

        // Test with slice of permissions
        let allowed_permissions = [always_allowed.clone(), role_based_allowed.clone()];
        let denied_permissions = [never_allowed.clone(), role_based_denied.clone()];

        assert!(user.has_any_permission(allowed_permissions));
        assert!(!user.has_any_permission(denied_permissions));

        // Test with single permission in collection
        assert!(user.has_any_permission(vec![always_allowed.clone()]));
        assert!(!user.has_any_permission(vec![never_allowed.clone()]));

        // Test with empty collection - should return false (no permissions to check)
        let empty_permissions: Vec<ConstantPermissions> = vec![];
        assert!(!user.has_any_permission(empty_permissions));

        // Test with user having no roles
        let empty_user = User::default();
        assert!(empty_user.has_any_permission(vec![always_allowed.clone()]));
        assert!(!empty_user.has_any_permission(vec![role_based_allowed.clone()]));
        assert!(
            !empty_user.has_any_permission(vec![never_allowed.clone(), role_based_denied.clone()])
        );
    }
}
