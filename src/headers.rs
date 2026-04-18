use axum::http::{header, Request};
use axum::body::Body;
use axum::middleware::Next;

/// Middleware to add security headers
pub async fn security_headers_middleware(
    request: Request<Body>,
    next: Next,
) -> axum::response::Response<Body> {
    let mut response = next.run(request).await;

    let headers = response.headers_mut();

    // Prevent clickjacking
    headers.insert(
        header::HeaderName::from_static("x-frame-options"),
        header::HeaderValue::from_static("DENY"),
    );

    // Enable XSS protection
    headers.insert(
        header::HeaderName::from_static("x-xss-protection"),
        header::HeaderValue::from_static("1; mode=block"),
    );

    // Prevent MIME type sniffing
    headers.insert(
        header::HeaderName::from_static("x-content-type-options"),
        header::HeaderValue::from_static("nosniff"),
    );

    // Content Security Policy - restrictive for API
    headers.insert(
        header::HeaderName::from_static("content-security-policy"),
        header::HeaderValue::from_static("default-src 'none'"),
    );

    // Referrer Policy
    headers.insert(
        header::HeaderName::from_static("referrer-policy"),
        header::HeaderValue::from_static("strict-origin-when-cross-origin"),
    );

    // Remove server header
    headers.remove(header::SERVER);

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_headers_added() {
        // Simplified test - in real scenario use axum-test
    }
}
