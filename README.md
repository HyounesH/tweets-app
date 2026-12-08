# Rust Tweets App

Rust Tweets App is a REST API built with **Rust**, **Axum**, **SQLx**, and **PostgreSQL** for managing users, tweets, feeds, and follow relationships. Docker Compose provisions the local PostgreSQL 17 instance, and SQLx handles compile-time verified queries and automatic database migrations on startup.

## Architecture

The API follows a layered architecture that separates HTTP routing, request handling, business logic, database access, and data models. A shared `sqlx::PgPool` connection pool is injected into all handlers via Axum state.

```mermaid
flowchart TD
    Client["HTTP Client"]
    Server["main.rs (Axum Server, PgPool, SQLx Migrations)"]

    subgraph Routes["Routes (src/routes/)"]
        UserRoutes["user_routers (/users)"]
        TweetRoutes["tweet_routers (/tweets)"]
        FollowerRoutes["follower_routers (/follows)"]
    end

    subgraph Handlers["Handlers (src/handlers/)"]
        UserHandler["user_handler"]
        TweetHandler["tweet_handler"]
        FollowerHandler["follower_handler"]
    end

    subgraph Services["Services (src/services/)"]
        UserService["user_service"]
        TweetService["tweet_service"]
        FollowerService["follower_service"]
    end

    subgraph Repositories["Repositories (src/repositories/)"]
        UserRepo["user_repository"]
        TweetRepo["tweet_repository"]
        FollowerRepo["follower_repository"]
    end

    Models["Models (src/models/) - User, CreateUser, Tweet, CreateTweet, ToggleFollow"]
    DB[("PostgreSQL 17 (users, tweets, follows)")]

    Client --> Server
    Server --> Routes

    UserRoutes --> UserHandler
    TweetRoutes --> TweetHandler
    FollowerRoutes --> FollowerHandler

    UserHandler --> UserService
    TweetHandler --> TweetService
    FollowerHandler --> FollowerService

    UserService --> UserRepo
    UserService --> TweetRepo
    TweetService --> TweetRepo
    FollowerService --> FollowerRepo

    Repositories --> DB
    Handlers -.-> Models
    Services -.-> Models
    Repositories -.-> Models
```

### Layer Responsibilities

| Layer | Directory | Responsibility |
| --- | --- | --- |
| **Entrypoint** | `src/main.rs` | Loads `.env`, connects `PgPool`, runs `sqlx::migrate!("./migrations")`, attaches state, and serves the Axum app on `127.0.0.0:3000`. |
| **Routes** | `src/routes/` | Combines domain routers (`user_routers`, `tweet_routers`, `follower_routers`) and maps paths/methods to handlers. |
| **Handlers** | `src/handlers/` | Extracts Axum `State<PgPool>`, `Path`, and `Json` payloads; calls services; maps results to HTTP status codes and JSON responses. |
| **Services** | `src/services/` | Coordinates domain operations and delegates persistence to repositories (e.g., `user_service::get_user_tweets` delegates to `tweet_repository`). |
| **Repositories** | `src/repositories/` | Executes compile-time verified SQLx queries (`query_as!`, `query_scalar!`) including joins and CTEs against PostgreSQL. |
| **Models** | `src/models/` | Defines `serde` request/response structs and `sqlx::FromRow` domain types. |

### Project Structure

```text
tweets-app/
├── docker-compose.yml
├── Cargo.toml
├── migrations/
│   ├── 01_create_users.sql
│   ├── 02_create_tweets.sql
│   └── 03_create_follows.sql
└── src/
    ├── main.rs
    ├── routes/
    │   ├── mod.rs
    │   ├── user_routers.rs
    │   ├── tweet_routers.rs
    │   └── follower_routers.rs
    ├── handlers/
    │   ├── mod.rs
    │   ├── user_handler.rs
    │   ├── tweet_handler.rs
    │   └── follower_handler.rs
    ├── services/
    │   ├── mod.rs
    │   ├── user_service.rs
    │   ├── tweet_service.rs
    │   └── follower_service.rs
    ├── repositories/
    │   ├── mod.rs
    │   ├── user_repository.rs
    │   ├── tweet_repository.rs
    │   └── follower_repository.rs
    └── models/
        ├── mod.rs
        ├── user.rs
        ├── tweet.rs
        └── follower.rs
```

## Database Schema

The PostgreSQL schema consists of three tables defined in `migrations/`. All foreign keys cascade on user deletion (`ON DELETE CASCADE`).

```mermaid
erDiagram
    USERS {
        uuid id PK "DEFAULT gen_random_uuid()"
        varchar username UK "VARCHAR(255), NOT NULL"
        varchar display_name "VARCHAR(255), nullable"
        text bio "nullable"
        text avatar_url "nullable"
        text banner_url "nullable"
        timestamptz created_at "NOT NULL, DEFAULT NOW()"
    }

    TWEETS {
        uuid id PK "DEFAULT gen_random_uuid()"
        uuid author_id FK "NOT NULL -> users(id)"
        text content "NOT NULL"
        timestamp created_at "NOT NULL, DEFAULT NOW()"
    }

    FOLLOWS {
        uuid follower_id PK,FK "NOT NULL -> users(id)"
        uuid following_id PK,FK "NOT NULL -> users(id)"
        timestamp created_at "NOT NULL, DEFAULT NOW()"
    }

    USERS ||--o{ TWEETS : "authors"
    USERS ||--o{ FOLLOWS : "follows (follower_id)"
    USERS ||--o{ FOLLOWS : "followed by (following_id)"
```

### Tables and Constraints

- **`users`** (`migrations/01_create_users.sql`): Stores user profiles with a generated UUID primary key and a `UNIQUE` `username`. Seeded with 24 sample users.
- **`tweets`** (`migrations/02_create_tweets.sql`): Stores tweets linked to `users(id)` via `author_id` (`ON DELETE CASCADE`). Seeded with 16 sample tweets.
- **`follows`** (`migrations/03_create_follows.sql`): Join table representing directed follow edges with a composite primary key `(follower_id, following_id)`, cascading foreign keys to `users(id)`, and `CHECK (follower_id <> following_id)` to prevent self-follows. Seeded with 6 sample relationships.

## API Reference

All endpoints accept and return JSON. Unhandled database errors return `500 Internal Server Error`.

| Method | Endpoint | Description | Request Body | Success Response |
| --- | --- | --- | --- | --- |
| `GET` | `/users` | List all users ordered by `username` | — | `200 OK` (`User[]`) |
| `POST` | `/users` | Create a new user | `CreateUser` | `201 Created` (`User`) |
| `GET` | `/users/{username}` | Fetch a single user by username | — | `200 OK` (`User`) / `404 Not Found` |
| `GET` | `/users/{username}/tweets` | List tweets by username (newest first) | — | `200 OK` (`Tweet[]`) |
| `GET` | `/tweets` | List all tweets with author details (newest first) | — | `200 OK` (`Tweet[]`) |
| `POST` | `/tweets` | Create a new tweet | `CreateTweet` | `201 Created` (`Tweet`) |
| `GET` | `/tweets/feed/{user_id}` | List tweets from users followed by `user_id` (newest first) | — | `200 OK` (`Tweet[]`) |
| `POST` | `/tweets/{tweet_id}` | Delete a tweet by UUID | — | `204 No Content` |
| `POST` | `/follows` | Atomically follow or unfollow a user | `ToggleFollow` | `200 OK` (`bool`: `true` if now following, `false` if unfollowed) |

### Request & Response Models

> **Note:** `created_at` is typed as `time::OffsetDateTime` on `User` and `time::PrimitiveDateTime` on `Tweet` (serialized with `time`'s default `serde` representation).

**`User`** (response):

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "username": "maya_chen",
  "display_name": "Maya Chen",
  "bio": "Designing thoughtful digital experiences. Coffee enthusiast.",
  "avatar_url": "https://...",
  "banner_url": "https://...",
  "created_at": "2026-01-01T12:00:00Z"
}
```

**`CreateUser`** (`POST /users` request):

```json
{
  "username": "jane_doe",
  "display_name": "Jane Doe"
}
```

**`Tweet`** (response, joined with author fields from `users`):

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440001",
  "author_id": "550e8400-e29b-41d4-a716-446655440000",
  "content": "Coffee, code, and a fresh perspective.",
  "created_at": "2026-01-01T12:00:00",
  "author_username": "maya_chen",
  "author_display_name": "Maya Chen",
  "author_avatar_url": "https://..."
}
```

**`CreateTweet`** (`POST /tweets` request):

```json
{
  "author_id": "550e8400-e29b-41d4-a716-446655440000",
  "content": "Hello from Rust Tweets App!"
}
```

**`ToggleFollow`** (`POST /follows` request):

```json
{
  "follower_id": "550e8400-e29b-41d4-a716-446655440000",
  "following_id": "550e8400-e29b-41d4-a716-446655440002"
}
```

## Prerequisites

- Docker with Docker Compose
- Rust and Cargo (Edition 2024 / Rust 1.85+)

## Getting Started

### 1. Configure the environment

Create a `.env` file in the project root with the database settings:

```env
POSTGRES_USER=postgres
POSTGRES_PASSWORD=postgres
POSTGRES_DATABASE=twitter
POSTGRES_PORT=5432
DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/twitter
```

The values for `POSTGRES_USER`, `POSTGRES_PASSWORD`, and `POSTGRES_DATABASE` must match the credentials and database name in `DATABASE_URL`.

### 2. Start PostgreSQL

Start the PostgreSQL 17 container in the background:

```bash
docker compose up -d postgres
```

Verify that the container is healthy:

```bash
docker compose ps
```

### 3. Initialize the database

> **Note:** SQLx verifies queries against the live database at compile time (`sqlx::query_as!` / `sqlx::query_scalar!`), so the schema must exist before compiling. The application also runs `sqlx::migrate!("./migrations")` automatically on startup.

Apply the migrations with `sqlx-cli` (recommended so `_sqlx_migrations` is tracked and seed statements are only executed once):

```bash
sqlx migrate run
```

Alternatively, apply the SQL files manually via `psql` in order:

```bash
docker compose exec -T postgres \
  psql -U postgres -d twitter -f /dev/stdin < migrations/01_create_users.sql
docker compose exec -T postgres \
  psql -U postgres -d twitter -f /dev/stdin < migrations/02_create_tweets.sql
docker compose exec -T postgres \
  psql -U postgres -d twitter -f /dev/stdin < migrations/03_create_follows.sql
```

If you changed `POSTGRES_USER` or `POSTGRES_DATABASE`, replace those values in the commands with the values from `.env`.

### 4. Run the Rust application

```bash
cargo run
```

The server binds to `http://127.0.0.0:3000` (configured in `src/main.rs`).

## Access PostgreSQL

Open an interactive PostgreSQL shell:

```bash
docker compose exec postgres psql -U postgres -d twitter
```

Useful SQL commands inside `psql`:

```sql
\dt
TABLE users;
TABLE tweets;
TABLE follows;
\q
```

## Stop the environment

Stop PostgreSQL without deleting the database data:

```bash
docker compose down
```

To also delete the persisted PostgreSQL volume:

```bash
docker compose down -v
```
