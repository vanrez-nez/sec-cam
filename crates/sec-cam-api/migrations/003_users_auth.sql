-- User authentication and authorization
-- Migration 003: Create users table for JWT authentication

-- Users table
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK(role IN ('admin', 'viewer')),
    token_expiration_hours INTEGER NOT NULL DEFAULT 24,

    -- Metadata
    created_at DATETIME NOT NULL,
    updated_at DATETIME NOT NULL,
    last_login DATETIME,

    -- Account status
    active BOOLEAN NOT NULL DEFAULT 1
);

-- Indexes for fast authentication lookups
CREATE UNIQUE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_role ON users(role);
CREATE INDEX idx_users_active ON users(active);
