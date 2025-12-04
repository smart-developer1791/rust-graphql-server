# Rust GraphQL Server

![Rust](https://img.shields.io/badge/rust-1.91.1-orange)
![GraphQL](https://img.shields.io/badge/async--graphql-5-lightgrey)
![Actix-web](https://img.shields.io/badge/actix--web-4-blue)
![Actix-CORS](https://img.shields.io/badge/actix--cors-0.7-lightgreen)
![Chrono](https://img.shields.io/badge/chrono-0.4-yellow)
![Tokio](https://img.shields.io/badge/tokio-1.0-purple)
![Render](https://img.shields.io/badge/render-deployed-brightgreen)

Simple GraphQL server written in Rust using **async-graphql** and **actix-web** with queries, mutations, and an interactive GraphiQL UI.

---

## Run Locally

1. Run the server:

```
cargo run
```

2. Open GraphiQL:

[http://localhost:8000/](http://localhost:8000/)

---

## Endpoints

| Path       | Method | Description                      |
|------------|--------|----------------------------------|
| `/graphql` | POST   | Main GraphQL endpoint            |
| `/`        | GET    | GraphiQL UI for interactive use  |

---

## GraphQL Queries (Examples)

### 1. Hello query

```
{
  hello
}
```

### 2. Get all users

```
{
  users {
    id
    name
    email
  }
}
```

### 3. Get a single user by ID

```
{
  user(id: "2") {
    id
    name
    email
  }
}
```

---

## GraphQL Mutation

### Send a message

```
mutation {
  sendMessage(message: "Hello world!") {
    message
    timestamp
  }
}
```

---

## Curl Examples

### Query Hello

``` 
curl -X POST http://localhost:8000/graphql \
  -H "Content-Type: application/json" \
  -d "{\"query\":\"{ hello }\"}"
```

### Query All Users

``` 
curl -X POST http://localhost:8000/graphql \
  -H "Content-Type: application/json" \
  -d "{\"query\":\"{ users { id name email } }\"}"
```

### Query Single User

``` 
curl -X POST http://localhost:8000/graphql \
  -H "Content-Type: application/json" \
  -d "{\"query\":\"{ user(id: \\\"2\\\") { id name email } }\"}"
```

### Mutation: Send Message

``` 
curl -X POST http://localhost:8000/graphql \
  -H "Content-Type: application/json" \
  -d "{\"query\":\"mutation { sendMessage(message: \\\"Hello from curl\\\") { message timestamp } }\"}"
```

---

## Features

- **GraphQL Queries**: `hello`, `users`, `user(id: ID)`  
- **GraphQL Mutation**: `sendMessage(message: String)`  
- **Interactive GraphiQL UI** at `/`  
- Runs on **actix-web** (async Rust)  
- Fully deployable on any Rust-compatible host  

---

## Technology Stack

- **Rust 1.91.1** – compiled, statically typed language  
- **async-graphql 5** – GraphQL implementation for Rust  
- **async-graphql-actix-web 5** – integration layer for actix-web  
- **actix-web 4** – high-performance async HTTP server  
- **actix-cors 0.7** – CORS middleware for cross-origin requests  
- **chrono 0.4** – DateTime library for timestamps  
- **tokio 1** – async runtime for async/await  

---

## Cargo.toml (Excerpt)

```
[package]
name = "rust-graphql-server"
version = "0.1.0"
edition = "2024"

[dependencies]
actix-web = "4"
async-graphql = "5"
async-graphql-actix-web = "5"
chrono = "0.4"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
actix-cors = "0.7"
```

---

## Deploy in 10 seconds

[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy)
