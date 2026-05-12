-- Create Books Table
CREATE TABLE IF NOT EXISTS books (
    id           SERIAL         PRIMARY KEY,
    title        VARCHAR(255)   NOT NULL,
    author       VARCHAR(255)   NOT NULL,
    isbn         VARCHAR(17),
    pages        INTEGER,
    created_at   TIMESTAMPTZ    NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ    NOT NULL DEFAULT NOW()
); 

-- Insert fake data
INSERT INTO books (title, author, isbn, pages) VALUES 
    ('The Rust Programming Language', 'Steve Klabnik', '978-1593278281', 560),
    ('Zero To Production In Rust', 'Luca Palmieri', '978-8409297184', 394),
    ('Programming Rust', 'Jim Blandy', '978-1492052590', 735);