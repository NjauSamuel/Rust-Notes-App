# 📝 Rust Notes API

A beautiful and simple RESTful API for managing your notes, built with **Rust**, **Axum**, and **SeaORM**.

## 🚀 Features

- **Fast & Safe**: Leverages Rust's performance and memory safety.
- **Async Architecture**: Built on top of the Axum web framework and Tokio runtime.
- **Database**: Uses SQLite with SeaORM for easy setup and robust ORM capabilities.
- **Migrations**: Built-in database versioning.

---

## 🛠️ Getting Started

### 1. Prerequisites

- **Rust**: [Install Rust](https://www.rust-lang.org/tools/install) (2024 edition)
- **SQLite**: The app uses SQLite, so no separate database server is required!

### 2. Setup & Run

First, clone the repository and navigate to the project directory. Then run the migrations and start the server:

```bash
# Run migrations to set up the database
cargo run --package migration

# Start the application
cargo run
```

The server will be running at `http://localhost:3000`.

---

## 🛣️ API Endpoints

### Notes

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/notes` | Retrieve all notes |
| `POST` | `/notes` | Create a new note |

---

## 📮 Testing with Postman

To test the API, you can use Postman or any other HTTP client.

### Create a New Note

- **URL**: `http://localhost:3000/notes`  
- **Method**: `POST`  
- **Headers**: `Content-Type: application/json`  
- **Body (Raw JSON)**:

```json
{
    "title": "Meeting Notes",
    "body": "Remember to discuss the new project architecture and timeline."
}
```

### List All Notes

- **URL**: `http://localhost:3000/notes`  
- **Method**: `GET`  

---

## 🏗️ Project Structure

- `src/handlers/`: Request handlers logic.
- `src/models/`: Database entities and DTOs.
- `src/routes/`: Route definitions.
- `migration/`: Database migration files.

---

Made with ❤️ using Rust.# 📝 Rust Notes API

A beautiful and simple RESTful API for managing your notes, built with **Rust**, **Axum**, and **SeaORM**.

## 🚀 Features

- **Fast & Safe**: Leverages Rust's performance and memory safety.
- **Async Architecture**: Built on top of the Axum web framework and Tokio runtime.
- **Database**: Uses SQLite with SeaORM for easy setup and robust ORM capabilities.
- **Migrations**: Built-in database versioning.

---

## 🛠️ Getting Started

### 1. Prerequisites

- **Rust**: [Install Rust](https://www.rust-lang.org/tools/install) (2024 edition)
- **SQLite**: The app uses SQLite, so no separate database server is required!

### 2. Setup & Run

First, clone the repository and navigate to the project directory. Then run the migrations and start the server:

```bash
# Run migrations to set up the database
cargo run --package migration

# Start the application
cargo run
```

The server will be running at `http://localhost:3000`.

---

## 🛣️ API Endpoints

### Notes

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/notes` | Retrieve all notes |
| `POST` | `/notes` | Create a new note |

---

## 📮 Testing with Postman

To test the API, you can use Postman or any other HTTP client.

### Create a New Note

- **URL**: `http://localhost:3000/notes`  
- **Method**: `POST`  
- **Headers**: `Content-Type: application/json`  
- **Body (Raw JSON)**:

```json
{
    "title": "Meeting Notes",
    "body": "Remember to discuss the new project architecture and timeline."
}
```

### List All Notes

- **URL**: `http://localhost:3000/notes`  
- **Method**: `GET`  

---

## 🏗️ Project Structure

- `src/handlers/`: Request handlers logic.
- `src/models/`: Database entities and DTOs.
- `src/routes/`: Route definitions.
- `migration/`: Database migration files.

---

Made with ❤️ using Rust.