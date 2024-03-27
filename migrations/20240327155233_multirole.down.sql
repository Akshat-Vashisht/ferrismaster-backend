-- Add down migration script here
DROP TABLE IF EXISTS user_roles;
DROP TABLE IF EXISTS role_permissions;

DROP TABLE IF EXISTS roles;
DROP TABLE IF EXISTS permissions;

-- Big if on the role in users table