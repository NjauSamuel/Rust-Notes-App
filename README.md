# 📝 Rust Notes API

A beautiful and simple RESTful API for managing your notes, built with **Rust**, **Axum**, and **SeaORM**.

## 🚀 Features

- **Fast & Safe**: Leverages Rust's performance and memory safety.
- **Auth Ready**: Built-in JWT authentication and password hashing with Argon2.
- **Async Architecture**: Powered by Axum and Tokio.
- **Database**: SQLite with SeaORM for robust ORM and easy setup.
- **Migrations**: Built-in database versioning.

---

## 🛠️ Getting Started

### 1. Prerequisites

- **Rust**: [Install Rust](https://www.rust-lang.org/tools/install) (2024 edition)
- **SQLite**: The app uses SQLite, so no separate database server is required!

### 2. Setup & Run

First, clone the repository and navigate to the project directory. Set your JWT secret, run the migrations, and start the server:

```bash
# Set JWT Secret (Required for Authentication)
# On Windows (PowerShell): $env:JWT_SECRET="your_secret_key"
export JWT_SECRET=your_super_secret_key

# Run migrations to set up the database
cargo run --package migration

# Start the application
cargo run
```

The server will be running at `http://localhost:3000`.

---

## 🛣️ API Endpoints

### Authentication

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `POST` | `/register` | Register a new user |
| `POST` | `/login` | Login and receive a JWT |

### Notes (Requires Authentication)

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/notes` | Retrieve your notes |
| `POST` | `/notes` | Create a new note |

---

## 📮 Testing with Postman

### 1. Register & Login

**Register a User**
- **URL**: `http://localhost:3000/register`
- **Method**: `POST`
- **Body (JSON)**:
```json
{
    "email": "user@example.com",
    "password": "password123"
}
```

**Login**
- **URL**: `http://localhost:3000/login`
- **Method**: `POST`
- **Body**: (Same as register)
- **Response**: Returns a JSON object with a `token`.

### 2. Manage Notes

For the following requests, add the following header:  
`Authorization: Bearer <your_token>`

**Create a Note**
- **URL**: `http://localhost:3000/notes`
- **Method**: `POST`
- **Body (JSON)**:
```json
{
    "title": "Rust Learning",
    "body": "Axum and SeaORM make a great stack!"
}
```

**List Your Notes**
- **URL**: `http://localhost:3000/notes`
- **Method**: `GET`

---

## 🏗️ Project Structure

- `src/handlers/`: Request handlers logic.
- `src/middleware/`: Authentication middleware.
- `src/models/`: Database entities and DTOs.
- `src/routes/`: Route definitions.
- `migration/`: Database migration files.

---

Made with ❤️ using Rust.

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
- **Auth Ready**: Built-in JWT authentication and password hashing with Argon2.
- **Async Architecture**: Powered by Axum and Tokio.
- **Database**: SQLite with SeaORM for robust ORM and easy setup.
- **Migrations**: Built-in database versioning.

---

## 🛠️ Getting Started

### 1. Prerequisites

- **Rust**: [Install Rust](https://www.rust-lang.org/tools/install) (2024 edition)
- **SQLite**: The app uses SQLite, so no separate database server is required!

### 2. Setup & Run

First, clone the repository and navigate to the project directory. Set your JWT secret, run the migrations, and start the server:

```bash
# Set JWT Secret (Required for Authentication)
# On Windows (PowerShell): $env:JWT_SECRET="your_secret_key"
export JWT_SECRET=your_super_secret_key

# Run migrations to set up the database
cargo run --package migration

# Start the application
cargo run
```

The server will be running at `http://localhost:3000`.

---

## 🛣️ API Endpoints

### Authentication

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `POST` | `/register` | Register a new user |
| `POST` | `/login` | Login and receive a JWT |

### Notes (Requires Authentication)

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/notes` | Retrieve your notes |
| `POST` | `/notes` | Create a new note |

---

## 📮 Testing with Postman

### 1. Register & Login

**Register a User**
- **URL**: `http://localhost:3000/register`
- **Method**: `POST`
- **Body (JSON)**:
```json
{
    "email": "user@example.com",
    "password": "password123"
}
```

**Login**
- **URL**: `http://localhost:3000/login`
- **Method**: `POST`
- **Body**: (Same as register)
- **Response**: Returns a JSON object with a `token`.

### 2. Manage Notes

For the following requests, add the following header:  
`Authorization: Bearer <your_token>`

**Create a Note**
- **URL**: `http://localhost:3000/notes`
- **Method**: `POST`
- **Body (JSON)**:
```json
{
    "title": "Rust Learning",
    "body": "Axum and SeaORM make a great stack!"
}
```

**List Your Notes**
- **URL**: `http://localhost:3000/notes`
- **Method**: `GET`

---

## 🏗️ Project Structure

- `src/handlers/`: Request handlers logic.
- `src/middleware/`: Authentication middleware.
- `src/models/`: Database entities and DTOs.
- `src/routes/`: Route definitions.
- `migration/`: Database migration files.

---

Made with ❤️ using Rust.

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