//! What the environment does and doesn't change. A test program of its own, with one test: setting a
//! variable while another thread reads the environment is not safe.

#[test]
#[expect(unsafe_code, reason = "set_var and remove_var: this program has no other test, so no other thread of it is using the environment")]
fn environment_variables_are_ignored_unless_asked_for() {
	// A bad value would make every read fail if the environment were consulted.
	unsafe { std::env::set_var("BLACK_SERDE_JSON_MAX_DEPTH", "not a number") };
	assert!(black_serde::json::parse("[1]").is_ok());
	assert!(black_serde::Limits::from_env("JSON", black_serde::Limits::JSON).is_err());
	unsafe { std::env::remove_var("BLACK_SERDE_JSON_MAX_DEPTH") };
}
