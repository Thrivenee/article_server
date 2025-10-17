# Axum Article API (with Postgres + Redis Cache)

A simple **Rust (Axum)** backend API for managing articles, integrated with **PostgreSQL** and **Redis caching**.

---

## Features

- CRUD operations for articles (`create`, `update`, `get`)
- Redis caching for faster reads (`/articles`)
- Cache invalidation endpoint
- Input validation for article `status` (`publish` | `draft`)
- 350ms artificial delay for demonstrating cache impact

---

## Tech Stack

- **Rust** (Axum Framework)
- **PostgreSQL** (SQLx)
- **Redis** (Caching)
- **Tokio** (Async runtime)
- **Serde** (Serialization)
- **dotenvy** (Environment variables)

---

## Setup Instructions

### Clone and Install Dependencies
```bash
git clone https://github.com/yourusername/axum-article-api.git
cd axum-article-api
cargo build
