use super::*;

#[test]
fn token_authenticator_accepts_allowed_token() {
    let auth = TokenAuthenticator::new(["dev-token".to_string()]);
    assert!(auth.validate("dev-token"));
    assert!(!auth.validate("bad-token"));
}
