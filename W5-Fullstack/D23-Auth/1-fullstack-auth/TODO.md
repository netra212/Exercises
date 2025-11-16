# TODO - Fullstack Auth

## ✅ Completed

- [x] Implement `ProtectedParentRoute` pattern for authentication
  - User resource for authentication checking
  - `is_authenticated` condition returning `Option<bool>`
  - Automatic redirect to `/login` for unauthenticated users
  - Protected routes: `/protected`, `/only-root`, `/todos`

## 📋 Future Enhancements

- [ ] Add role-based access control (RBAC) for `/only-root` route
  - Check if user has `Root` role
  - Create `ProtectedParentRoute` with role condition

- [ ] Implement remember me functionality
  - Add checkbox to login form
  - Extend session duration for remembered users

- [ ] Add user profile editing
  - Update first name, last name
  - Change password functionality

- [ ] Add email verification flow
  - Send verification email on signup
  - Verify email before allowing login

- [ ] Add password reset functionality
  - Forgot password link
  - Email with reset token
  - Reset password form
