-- Create books table in app_schema schema
CREATE TABLE IF NOT EXISTS app_schema.books
(
    unid                         UUID PRIMARY KEY               NOT NULL DEFAULT gen_random_uuid(),
    title                        CHARACTER VARYING(255)         NOT NULL,
    author                       CHARACTER VARYING(255)         NOT NULL,
    year                         INTEGER                        NOT NULL,
    img_url                      CHARACTER VARYING(1024),
    created_at                   TIMESTAMPTZ                    NOT NULL DEFAULT now(),
    updated_at                   TIMESTAMPTZ                    NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_access_control_db_books_title ON app_schema.books (title);
CREATE INDEX IF NOT EXISTS idx_access_control_db_books_author ON app_schema.books (author);
CREATE INDEX IF NOT EXISTS idx_access_control_db_books_year ON app_schema.books (year);
CREATE INDEX IF NOT EXISTS idx_access_control_db_books_created_at ON app_schema.books (created_at);
CREATE INDEX IF NOT EXISTS idx_access_control_db_books_updated_at ON app_schema.books (updated_at);

-- Insert sample book data
INSERT INTO app_schema.books (title, author, year, img_url) VALUES
('The Great Gatsby', 'F. Scott Fitzgerald', 1925, 'https://m.media-amazon.com/images/I/71FTb9X6wsL._AC_UF1000,1000_QL80_.jpg'),
('To Kill a Mockingbird', 'Harper Lee', 1960, 'https://m.media-amazon.com/images/I/71FxgtFKcQL._AC_UF1000,1000_QL80_.jpg'),
('1984', 'George Orwell', 1949, 'https://m.media-amazon.com/images/I/71kxa1-0mfL._AC_UF1000,1000_QL80_.jpg'),
('The Hobbit', 'J.R.R. Tolkien', 1937, 'https://m.media-amazon.com/images/I/710+HcoP38L._AC_UF1000,1000_QL80_.jpg'),
('Pride and Prejudice', 'Jane Austen', 1813, 'https://m.media-amazon.com/images/I/71Q1tPupKjL._AC_UF1000,1000_QL80_.jpg');