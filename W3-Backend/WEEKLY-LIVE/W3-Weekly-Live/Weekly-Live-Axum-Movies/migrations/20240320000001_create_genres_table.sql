-- Create Genres Table
CREATE TABLE IF NOT EXISTS genres (
    id     SERIAL        PRIMARY KEY,
    name   VARCHAR(100)  NOT NULL UNIQUE
);

-- Insert seed data
INSERT INTO genres (name) VALUES
    ('Action'),
    ('Comedy'),
    ('Drama'),
    ('Sci-Fi'),
    ('Horror'),
    ('Romance'),
    ('Thriller'),
    ('Animation');
