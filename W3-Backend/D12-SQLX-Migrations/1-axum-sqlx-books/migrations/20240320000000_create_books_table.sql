-- Create Books Table
CREATE TABLE IF NOT EXISTS books (
    id        SERIAL         PRIMARY KEY,
    title     VARCHAR(255)   NOT NULL,
    author    VARCHAR(255)   NOT NULL,
    year      SMALLINT       NOT NULL
);

-- Insert fake data
INSERT INTO books (title, author, year) VALUES
    ('The Rust Programming Language', 'Steve Klabnik and Carol Nichols', 2018),
    ('Programming Rust', 'Jim Blandy and Jason Orendorff', 2021),
    ('Rust in Action', 'Tim McNamara', 2021);
