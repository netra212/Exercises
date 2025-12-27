-- Create Users Table
CREATE TABLE IF NOT EXISTS users (
    id        SERIAL        PRIMARY KEY,
    username  VARCHAR(100)  NOT NULL UNIQUE,
    email     VARCHAR(255)  NOT NULL UNIQUE
);

-- Insert seed data
INSERT INTO users (username, email) VALUES
    ('cinephile42', 'cinephile42@example.com'),
    ('moviebuff', 'moviebuff@example.com'),
    ('filmcritic', 'filmcritic@example.com'),
    ('popcornlover', 'popcornlover@example.com'),
    ('screenwriter', 'screenwriter@example.com');
