-- Create Movies Table
CREATE TABLE IF NOT EXISTS movies (
    id            SERIAL        PRIMARY KEY,
    title         VARCHAR(255)  NOT NULL,
    release_year  SMALLINT,
    director      VARCHAR(255),
    genre_id      INTEGER       REFERENCES genres(id)
);

-- Insert seed data
INSERT INTO movies (title, release_year, director, genre_id) VALUES
    ('The Matrix', 1999, 'Lana Wachowski', 4),
    ('Inception', 2010, 'Christopher Nolan', 4),
    ('The Godfather', 1972, 'Francis Ford Coppola', 3),
    ('Pulp Fiction', 1994, 'Quentin Tarantino', 7),
    ('The Dark Knight', 2008, 'Christopher Nolan', 1),
    ('Forrest Gump', 1994, 'Robert Zemeckis', 3),
    ('The Shawshank Redemption', 1994, 'Frank Darabont', 3),
    ('Toy Story', 1995, 'John Lasseter', 8);
