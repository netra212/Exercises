-- Create Movie_Actors Junction Table
CREATE TABLE IF NOT EXISTS movie_actors (
    movie_id  INTEGER  REFERENCES movies(id),
    actor_id  INTEGER  REFERENCES actors(id),
    PRIMARY KEY (movie_id, actor_id)
);

-- Insert seed data (linking actors to movies)
INSERT INTO movie_actors (movie_id, actor_id) VALUES
    (1, 1),  -- The Matrix - Keanu Reeves
    (2, 2),  -- Inception - Leonardo DiCaprio
    (3, 3),  -- The Godfather - Marlon Brando
    (4, 4),  -- Pulp Fiction - Samuel L. Jackson
    (5, 5),  -- The Dark Knight - Christian Bale
    (6, 6),  -- Forrest Gump - Tom Hanks
    (7, 7),  -- The Shawshank Redemption - Morgan Freeman
    (8, 8);  -- Toy Story - Tim Allen
