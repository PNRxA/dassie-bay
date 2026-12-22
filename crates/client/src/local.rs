//! The embedded server used for solo play and hosting.
use crate::config::Overrides;

pub struct Local {}

impl Local {
    /// Start a bay on this computer and return it with the URL to connect to.
    pub fn start(_bay: &str, _public: bool, _port: u16, _password: &str, _over: &Overrides) -> Result<(Local, String), String> {
        Err("The bay server isn't built in yet.".into())
    }
    pub fn stop(self) {}
}
