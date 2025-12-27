-- Create Actors Table
CREATE TABLE IF NOT EXISTS actors (
    id          SERIAL        PRIMARY KEY,
    name        VARCHAR(255)  NOT NULL,
    birth_year  SMALLINT
);

-- Insert seed data
INSERT INTO actors (name, birth_year) VALUES
    ('Keanu Reeves', 1964),
    ('Leonardo DiCaprio', 1974),
    ('Marlon Brando', 1924),
    ('Samuel L. Jackson', 1948),
    ('Christian Bale', 1974),
    ('Tom Hanks', 1956),
    ('Morgan Freeman', 1937),
    ('Tim Allen', 1953);
