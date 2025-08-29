-- Create URLs Table for URL Shortener
CREATE TABLE IF NOT EXISTS urls (
    id            SERIAL        PRIMARY KEY,
    original_url  TEXT          NOT NULL,
    short_code    VARCHAR(8)    NOT NULL UNIQUE,
    click_count   INTEGER       NOT NULL DEFAULT 0,
    created_at    TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);

-- Create index for faster lookups by short_code
CREATE INDEX IF NOT EXISTS idx_urls_short_code ON urls(short_code);

-- Insert fake data for testing
INSERT INTO urls (original_url, short_code, click_count) VALUES
('https://www.google.com', 'ggl123', 15),
('https://www.github.com', 'gh456', 8),
('https://www.rust-lang.org', 'rust01', 42)