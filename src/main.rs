use actix_web::{web, App, HttpServer, Responder, HttpResponse};
use async_graphql::{Schema, Object, Context, ID};
use async_graphql_actix_web::{GraphQLRequest, GraphQLResponse};
use std::sync::Mutex;
use chrono::Utc;
use actix_cors::Cors;

// ---------------------------
// In-memory User data
// ---------------------------

// Define a simple User struct for demonstration purposes.
// This represents a user in memory with id, name, and email.
#[derive(Clone)]
struct User {
    id: i32,
    name: String,
    email: String,
}

// ---------------------------
// Shared application state
// ---------------------------

// AppState stores all mutable data that our GraphQL resolvers will access.
// Mutex is used to allow safe mutable access across threads.
struct AppState {
    users: Mutex<Vec<User>>,
}

// ---------------------------
// GraphQL Types
// ---------------------------

// UserType is the GraphQL representation of our User struct.
struct UserType(User);

#[Object]
impl UserType {
    // GraphQL field for `id`. Converted to string for GraphQL ID type.
    async fn id(&self) -> ID {
        ID(self.0.id.to_string())
    }

    // GraphQL field for `name`.
    async fn name(&self) -> &str {
        &self.0.name
    }

    // GraphQL field for `email`.
    async fn email(&self) -> &str {
        &self.0.email
    }
}

// MessageType is returned by the send_message mutation.
struct MessageType {
    message: String,
    timestamp: String,
}

#[Object]
impl MessageType {
    // Return the message string
    async fn message(&self) -> &str {
        &self.message
    }

    // Return the timestamp string
    async fn timestamp(&self) -> &str {
        &self.timestamp
    }
}

// ---------------------------
// GraphQL Query Root
// ---------------------------

// This struct defines all read-only GraphQL queries.
struct QueryRoot;

#[Object]
impl QueryRoot {
    // Simple "hello" query to test server
    async fn hello(&self) -> &str {
        "Hello from GraphQL!"
    }

    // Return a list of all users
    async fn users(&self, ctx: &Context<'_>) -> Vec<UserType> {
        // Access shared AppState safely via async-graphql context
        let data = ctx.data_unchecked::<AppState>();
        let users = data.users.lock().unwrap(); // Lock mutex to access vector
        users.iter().cloned().map(UserType).collect()
    }

    // Return a single user by ID
    async fn user(&self, ctx: &Context<'_>, id: ID) -> Option<UserType> {
        let data = ctx.data_unchecked::<AppState>();
        let users = data.users.lock().unwrap();
        // Compare string representation of id with User.id
        users.iter().find(|u| u.id.to_string() == id.as_str()).cloned().map(UserType)
    }
}

// ---------------------------
// GraphQL Mutation Root
// ---------------------------

// This struct defines all GraphQL mutations (write/update operations)
struct MutationRoot;

#[Object]
impl MutationRoot {
    // Use snake_case for Rust method but keep camelCase in GraphQL
    #[graphql(name = "sendMessage")]
    async fn send_message(&self, message: String) -> MessageType {
        // Return the message along with the current UTC timestamp
        MessageType {
            message,
            timestamp: Utc::now().to_rfc3339(),
        }
    }
}

// ---------------------------
// GraphiQL HTML (GraphQL IDE)
// ---------------------------

// This constant serves the in-browser IDE at the root path `/`.
// Users can execute GraphQL queries and mutations directly in the browser.
const GRAPHIQL_HTML: &str = r#"<!DOCTYPE html>
<html>
  <head>
    <meta charset="utf-8" />
    <title>Rust GraphQL Server</title>
    <link
      href="https://unpkg.com/graphiql@2.2.0/graphiql.min.css"
      rel="stylesheet"
    />
  </head>
  <body style="margin:0; height:100vh;">
    <div id="graphiql" style="height:100vh"></div>

    <!-- Load React and ReactDOM -->
    <script src="https://unpkg.com/react@17/umd/react.production.min.js"></script>
    <script src="https://unpkg.com/react-dom@17/umd/react-dom.production.min.js"></script>
    <!-- Load GraphiQL library -->
    <script src="https://unpkg.com/graphiql@2.2.0/graphiql.min.js"></script>

    <script>
      // GraphQL fetcher function for GraphiQL
      const graphQLFetcher = (graphQLParams) =>
        fetch("/graphql", {
          method: "post",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(graphQLParams),
        }).then((response) => response.json());

      // Render GraphiQL UI into the div
      ReactDOM.render(
        React.createElement(GraphiQL, { fetcher: graphQLFetcher }),
        document.getElementById("graphiql")
      );
    </script>
  </body>
</html>"#;

// ---------------------------
// Main function (entry point)
// ---------------------------

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Create initial in-memory users
    let app_state = AppState {
        users: Mutex::new(vec![
            User { id: 1, name: "Alice".into(), email: "alice@example.com".into() },
            User { id: 2, name: "Bob".into(), email: "bob@example.com".into() },
            User { id: 3, name: "Carol".into(), email: "carol@example.com".into() },
        ]),
    };

    // Build the GraphQL schema
    // Note: AppState is moved into the schema and shared via context
    let schema = Schema::build(QueryRoot, MutationRoot, async_graphql::EmptySubscription)
        .data(app_state) // Pass ownership to schema
        .finish();

    println!("Server running at http://localhost:8000");

    // Start Actix web server
    HttpServer::new(move || {
        App::new()
            .wrap(Cors::permissive()) // Enable CORS for testing in browser
            .app_data(web::Data::new(schema.clone())) // Provide schema to HTTP handlers
            .route("/graphql", web::post().to(graphql_handler)) // GraphQL POST endpoint
            .route("/", web::get().to(graphiql)) // GraphiQL IDE
    })
    .bind("0.0.0.0:8000")? // Bind to all interfaces on port 8000
    .run()
    .await
}

// ---------------------------
// GraphQL POST handler
// ---------------------------

async fn graphql_handler(
    schema: web::Data<Schema<QueryRoot, MutationRoot, async_graphql::EmptySubscription>>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    // Execute the incoming GraphQL query or mutation
    schema.execute(req.into_inner()).await.into()
}

// ---------------------------
// GraphiQL handler
// ---------------------------

async fn graphiql() -> impl Responder {
    // Return the static GraphiQL HTML page
    HttpResponse::Ok().content_type("text/html").body(GRAPHIQL_HTML)
}
