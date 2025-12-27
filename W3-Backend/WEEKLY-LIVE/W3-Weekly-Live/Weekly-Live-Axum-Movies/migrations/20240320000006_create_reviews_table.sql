-- Create Reviews Table
CREATE TABLE IF NOT EXISTS reviews (
    id           SERIAL                    PRIMARY KEY,
    movie_id     INTEGER                   REFERENCES movies(id),
    user_id      INTEGER                   REFERENCES users(id),
    rating       SMALLINT                  CHECK (rating >= 1 AND rating <= 10),
    review_text  TEXT,
    review_date  TIMESTAMP WITH TIME ZONE  DEFAULT NOW()
);

-- Insert seed data
INSERT INTO reviews (movie_id, user_id, rating, review_text) VALUES
    (1, 1, 10, 'A groundbreaking sci-fi masterpiece that redefined the genre.'),
    (2, 2, 9, 'Mind-bending plot with stunning visuals. Nolan at his best.'),
    (3, 3, 10, 'An offer you cannot refuse. Timeless classic.'),
    (4, 4, 9, 'Tarantino''s dialogue is simply unmatched.'),
    (5, 5, 10, 'The definitive superhero movie. Heath Ledger was phenomenal.'),
    (6, 1, 9, 'Life is like a box of chocolates. Heartwarming story.'),
    (7, 2, 10, 'Hope is a good thing. One of the best films ever made.'),
    (8, 3, 8, 'You''ve got a friend in me. Pixar''s first and still magical.');
