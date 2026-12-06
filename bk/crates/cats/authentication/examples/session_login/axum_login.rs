// TODO Reviewed ??-??-2026.

// ANCHOR: example
//! Cookie-based login with `axum-login`, in-memory sessions and permissions.
//!
//! ### Cookie-Based Login and Session Management
//!
//! Cookie-based session management maintains user authentication state across
//! HTTP requests:
//! 1. Upon successful authentication (verifying username and password hash), the server creates a
//!    unique session record in a session store (`MemoryStore`, Redis, or SQL database) and
//!    associates it with the user ID.
//! 2. The server sends a HTTP `Set-Cookie` header containing an encrypted/signed session ID token
//!    back to the client browser.
//! 3. On subsequent requests, the browser automatically includes the session cookie in the `Cookie`
//!    header.
//! 4. Middleware (`axum-login`) extracts the session ID, loads the session and user permissions
//!    from the backend, and authorizes access to protected routes.
//!
//! Production notes: set `Secure`, `HttpOnly` and `SameSite` on the session
//! cookie (`SessionManagerLayer::with_secure` / `with_same_site`), keep
//! `HttpOnly` on, call `AuthSession::login` after authenticating (it cycles the
//! session ID, which prevents session fixation), and protect state-changing
//! forms against CSRF.

use std::collections::HashMap;
use std::collections::HashSet;
use std::convert::Infallible;
use std::sync::Arc;

use axum::Form;
use axum::Router;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::routing::post;
use axum_login::AuthManagerLayerBuilder;
use axum_login::AuthUser;
use axum_login::AuthnBackend;
use axum_login::AuthzBackend;
use axum_login::UserId;
use axum_login::login_required;
use axum_login::permission_required;
use serde::Deserialize;
use tower_sessions::MemoryStore;
use tower_sessions::SessionManagerLayer;

use super::hashing;

/// A user. The `AuthUser` hash invalidates sessions when the password changes.
#[derive(Clone, Debug)]
pub struct User {
    /// Stable identifier used to retrieve and update this user.
    id: i64,

    /// Account username.
    username: String,

    /// Stored password hash.
    password_hash: String,

    /// Permissions granted to this user.
    permissions: HashSet<String>,
}

impl AuthUser for User {
    /// Alias for `i64` used to represent id.
    type Id = i64;

    /// Returns the stable identifier used by the session backend.
    fn id(&self) -> i64 {
        self.id
    }

    /// Returns the password hash used to invalidate sessions after password changes.
    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.as_bytes()
    }
}

/// Credentials posted by the login form.
#[derive(Clone, Debug, Deserialize)]
pub struct Credentials {
    /// Account username.
    username: String,

    /// Credential checked by the authentication flow before a session is issued.
    password: String,
}

/// An in-memory user store. Replace with a database in a real application.
#[derive(Clone)]
pub struct Backend {
    /// Users indexed by their stable identifiers for authentication and authorization lookups.
    users: Arc<HashMap<i64, User>>,

    /// Hash verified when the username is unknown, so that the response time
    /// does not reveal which usernames exist.
    dummy_hash: Arc<String>,
}

impl Backend {
    /// Constructs a new in-memory authentication and authorization backend.
    /// Computes a dummy password hash in advance so unknown usernames incur
    /// comparable password-verification work, reducing timing-based username
    /// enumeration.
    ///
    /// # Arguments
    ///
    /// * `users` - Initial user records, indexed by each user's identifier.
    ///
    /// # Errors
    ///
    /// Returns an error if hashing the dummy password fails.
    ///
    /// # Concurrency
    ///
    /// Internal state is wrapped in `Arc` references, allowing safe concurrent
    /// access across multiple worker threads handling incoming HTTP requests.
    pub fn new(users: Vec<User>) -> anyhow::Result<Self> {
        Ok(Self {
            users: Arc::new(users.into_iter().map(|u| (u.id, u)).collect()),
            dummy_hash: Arc::new(hashing::hash("dummy password")?),
        })
    }
}

impl AuthnBackend for Backend {
    /// Alias for `Credentials` used to represent credentials.
    type Credentials = Credentials;
    /// Alias for `Infallible` used to represent error.
    type Error = Infallible;
    /// Alias for `User` used to represent user.
    type User = User;

    /// Checks a submitted username and password against the in-memory user store.
    ///
    /// # Arguments
    ///
    /// * `creds` - Username and password submitted by the login form.
    ///
    /// # Returns
    ///
    /// The matching user when the password is valid, or `None` for an unknown user or bad password.
    async fn authenticate(&self, creds: Credentials) -> Result<Option<User>, Infallible> {
        let user = self.users.values().find(|u| u.username == creds.username);
        // Always run one verification, whether or not the user exists.
        let stored = user.map_or(self.dummy_hash.as_str(), |u| &u.password_hash);
        let ok = hashing::verify(&creds.password, stored);
        Ok(user.filter(|_| ok).cloned())
    }

    /// Looks up a user by the identifier supplied by axum-login.
    ///
    /// # Arguments
    ///
    /// * `id` - User identifier to look up.
    ///
    /// # Returns
    ///
    /// The matching user, or `None` if the ID is not present in the in-memory store.
    async fn get_user(&self, id: &UserId<Self>) -> Result<Option<User>, Infallible> {
        Ok(self.users.get(id).cloned())
    }
}

impl AuthzBackend for Backend {
    /// Permission names stored on a user account.
    type Permission = String;

    /// Returns the permissions assigned to `user`.
    ///
    /// # Arguments
    ///
    /// * `user` - User whose permissions are requested.
    ///
    /// # Returns
    ///
    /// A copy of the user's permission names.
    async fn get_user_permissions(&self, user: &User) -> Result<HashSet<String>, Infallible> {
        Ok(user.permissions.clone())
    }
}

/// Axum Login session type backed by the in-memory authentication backend.
type AuthSession = axum_login::AuthSession<Backend>;

/// Authenticates submitted credentials and logs the user into the active session.
///
/// Verifies the provided credentials against the authentication backend.
/// On successful credential verification, cycles the session ID via `session.login`
/// to protect against session fixation attacks and returns `StatusCode::OK`.
/// If the credentials do not match or the user does not exist, returns `StatusCode::UNAUTHORIZED`.
/// Any backend or session store failure results in `StatusCode::INTERNAL_SERVER_ERROR`.
/// Handlers run asynchronously and concurrently on the Axum runtime.
async fn login(session: AuthSession, Form(creds): Form<Credentials>) -> impl IntoResponse {
    match session.authenticate(creds).await {
        Ok(Some(user)) => match session.login(&user).await {
            Ok(()) => StatusCode::OK,
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
        },
        Ok(None) => StatusCode::UNAUTHORIZED,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// Renders a greeting for authenticated users on a protected route.
///
/// Reads the authenticated user identity from the session state.
/// Protected by the `login_required!` middleware layer, redirecting
/// unauthenticated visitors to `/login`.
/// Executes asynchronously and can be invoked concurrently by multiple requests.
async fn protected(session: AuthSession) -> String {
    match session.user().await {
        Some(user) => format!("Hello, {}!", user.username),
        None => "Hello, stranger!".to_owned(),
    }
}

/// Renders the administrative area content.
///
/// Protected by the `permission_required!` middleware requiring the `admin.read`
/// permission. Returns `StatusCode::FORBIDDEN` if the user lacks the permission.
/// Executes asynchronously and can be called concurrently across worker tasks.
async fn admin() -> &'static str {
    "Admin area"
}

/// Builds the application router with configured routes and authentication middleware.
///
/// # Arguments
///
/// Accepts the initialized `backend` and registers the session manager layer along
/// with authentication and authorization route layers.
/// The resulting `Router` is safe to share and clone across concurrent request worker threads.
pub fn app(backend: Backend) -> Router {
    // In-memory sessions: lost on restart. Use a database-backed store in
    // production, e.g. `tower-sessions-sqlx-store`.
    let session_layer = SessionManagerLayer::new(MemoryStore::default()).with_secure(false); // `true` when served over HTTPS.
    let auth_layer = AuthManagerLayerBuilder::new(backend, session_layer).build();

    Router::new()
        .route("/admin", get(admin))
        .route_layer(permission_required!(Backend, "admin.read"))
        .route("/protected", get(protected))
        .route_layer(login_required!(Backend, login_url = "/login"))
        .route("/login", post(login))
        .layer(auth_layer)
}
// ANCHOR_END: example

/// Initializes the application router with a backend containing a demo user.
fn main() -> anyhow::Result<()> {
    let user = User {
        id: 1,
        username: "alice".to_owned(),
        password_hash: hashing::hash("secret")?,
        permissions: std::iter::once("admin.read".to_owned()).collect(),
    };
    let _router = app(Backend::new(vec![user])?);
    println!("Successfully initialized the session login router.");
    Ok(())
}

/// Runs the session login example.
///
/// # Errors
///
/// Returns an error if a step of the example fails.
pub fn run() -> anyhow::Result<()> {
    main()
}

/// Tests behavior implemented by the surrounding module.
#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::Request;
    use axum::http::Response;
    use axum::http::header;
    use http_body_util::BodyExt;
    use tower::ServiceExt as _;

    use super::*;

    /// Builds a router with two hashed-password fixtures and distinct permission sets.
    fn test_app() -> anyhow::Result<Router> {
        let user = |id, name: &str, perms: &[&str]| -> anyhow::Result<User> {
            Ok(User {
                id,
                username: name.to_owned(),
                password_hash: hashing::hash("secret")?,
                permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
            })
        };
        Ok(app(Backend::new(vec![
            user(1, "alice", &["admin.read"])?,
            user(2, "bob", &[])?,
        ])?))
    }

    /// Sends a login request and returns the router's response.
    ///
    /// # Arguments
    ///
    /// * `app` - Router serving the login endpoint.
    /// * `name` - Username submitted to the endpoint.
    /// * `pw` - Password submitted to the endpoint.
    ///
    /// # Errors
    ///
    /// Returns an error if the request body cannot be built or the router fails.
    async fn login_as(app: &Router, name: &str, pw: &str) -> anyhow::Result<Response<Body>> {
        let request = Request::post("/login")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(format!("username={name}&password={pw}")))?;
        Ok(app.clone().oneshot(request).await?)
    }

    /// Returns the first cookie pair from an HTTP response, if its header is valid.
    ///
    /// # Arguments
    ///
    /// * `response` - Data produced for the caller by the surrounding axum_login workflow.
    fn cookie(response: &Response<Body>) -> Option<String> {
        let value = response.headers().get(header::SET_COOKIE)?.to_str().ok()?;
        value.split(';').next().map(str::to_owned)
    }

    /// Sends a request with an optional session cookie and returns its response.
    ///
    /// # Arguments
    ///
    /// * `app` - Router that handles the request.
    /// * `uri` - Request path to call.
    /// * `cookie` - Optional cookie header value.
    ///
    /// # Errors
    ///
    /// Returns an error if the request cannot be built or the router fails.
    async fn get_with(
        app: &Router,
        uri: &str,
        cookie: Option<&str>,
    ) -> anyhow::Result<Response<Body>> {
        let mut builder = Request::get(uri);
        if let Some(c) = cookie {
            builder = builder.header(header::COOKIE, c);
        }
        Ok(app.clone().oneshot(builder.body(Body::empty())?).await?)
    }

    /// Confirms unauthenticated requests are redirected to the login route.
    #[tokio::test]
    async fn unauthenticated_is_redirected() -> anyhow::Result<()> {
        let app = test_app()?;
        let response = get_with(&app, "/protected", None).await?;
        assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
        Ok(())
    }

    /// Confirms invalid and unknown credentials receive the same rejection.
    #[tokio::test]
    async fn wrong_or_unknown_credentials_are_rejected() -> anyhow::Result<()> {
        let app = test_app()?;
        assert_eq!(
            login_as(&app, "alice", "nope").await?.status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            login_as(&app, "mallory", "secret").await?.status(),
            StatusCode::UNAUTHORIZED
        );
        Ok(())
    }

    /// Verifies that the login then access.
    #[tokio::test]
    async fn login_then_access() -> anyhow::Result<()> {
        let app = test_app()?;
        let response = login_as(&app, "alice", "secret").await?;
        assert_eq!(response.status(), StatusCode::OK);
        let session = cookie(&response).ok_or_else(|| anyhow::anyhow!("no cookie"))?;

        let response = get_with(&app, "/protected", Some(&session)).await?;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await?.to_bytes();
        assert_eq!(&*body, b"Hello, alice!");
        Ok(())
    }

    /// Confirms that the permission is required for admin.
    #[tokio::test]
    async fn permission_is_required_for_admin() -> anyhow::Result<()> {
        let app = test_app()?;
        let alice = cookie(&login_as(&app, "alice", "secret").await?)
            .ok_or_else(|| anyhow::anyhow!("no cookie"))?;
        let bob = cookie(&login_as(&app, "bob", "secret").await?)
            .ok_or_else(|| anyhow::anyhow!("no cookie"))?;

        assert_eq!(
            get_with(&app, "/admin", Some(&alice)).await?.status(),
            StatusCode::OK
        );
        assert_eq!(
            get_with(&app, "/admin", Some(&bob)).await?.status(),
            StatusCode::FORBIDDEN
        );
        Ok(())
    }

    /// Verifies axum login entry point.
    #[test]
    fn test_axum_login_entry_point() -> anyhow::Result<()> {
        main()
    }
}
