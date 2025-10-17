CREATE TABLE IF NOT EXISTS articles (
    id SERIAL PRIMARY KEY,
    heading TEXT NOT NULL,
    description TEXT NOT NULL,
    image_url TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('draft', 'publish')),
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
