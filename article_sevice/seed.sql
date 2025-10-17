-- seed.sql

INSERT INTO articles (heading, description, image_url, status)
VALUES
('Rust Web Development', 'Learn to build APIs using Axum and SQLx', 'https://example.com/rust-api.jpg', 'publish'),
('Intro to PostgreSQL', 'Understanding tables, queries, and indexes', 'https://example.com/postgres.jpg', 'draft'),
('Deploying Rust Apps', 'How to deploy Rust web servers with Docker', 'https://example.com/docker.jpg', 'publish');