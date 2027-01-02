## Axum Basics

Coding by hand and learning the basics of Axum, a Web Rust Framework.

Following this tutorial
https://www.youtube.com/watch?v=iPNEhKMIqNg&list=PLKWsQkI7sFvo&index=2

## Project Structure

```
├── migrations
│   ├── 20270102020015_create_tasks.down.sql
│   └── 20270102020015_create_tasks.up.sql
├── src
│   ├── handlers
│   │   ├── mod.rs
│   │   └── tasks.rs
│   ├── logging.rs
│   ├── main.rs
│   ├── models.rs
│   ├── routes.rs
│   └── state.rs
├── Cargo.lock
├── Cargo.toml
└── README.md
```
`tree -L 3 -I 'target|.git|data.db' --dirsfirst`

---

## Setup prerequisites
#### Install Rust / Cargo (if not present)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Then restart your shell (or `source "$HOME/.cargo/env"`) and verify:
```bash
rustc --version
cargo --version
```

> `sqlx 0.9.1` requires Rust `1.94.0` or newer; use `rustup update` if your toolchain is older.

#### Install sqlx-cli (SQLite only)
```bash
cargo install sqlx-cli --no-default-features --features sqlite,rustls
```
Verify with `sqlx --version`.

#### Environment
Create `.env` file from `.env.example`.
```bash
cp .env.example .env
```

## sqlx-cli use

Always use sqlx-cli for migrations, always setting `-r` flag for reversible pairs (up/down). Don't use `--sequential` flag, always timestamp.

#### Create migration
```bash
sqlx migrate add -r create_tasks
```
#### Created pairs
```
migrations/
  20270101120000_create_tasks.up.sql
  20270101120000_create_tasks.down.sql
```
#### *.up.sql code
```sql
CREATE TABLE tasks (
    id    INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT    NOT NULL,
    done  BOOLEAN NOT NULL DEFAULT 0
);
```
#### *.down.sql code
```sql
DROP TABLE tasks;
```
#### Apply migrations:
```bash
sqlx migrate run
sqlx migrate info
```
#### Test revert last one
```bash
sqlx migrate revert --dry-run
sqlx migrate revert
sqlx migrate run
```
#### Revert all
```bash
sqlx migrate revert --target-version 0
```
#### Revert to specific migration
```bash
sqlx migrate revert --target-version 20270101120000
```
