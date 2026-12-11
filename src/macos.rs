use crate::User;
use objc2_foundation::{NSFullUserName, NSHomeDirectory, NSUserName};
use std::path::PathBuf;

impl User {
    /// Returns the current user.
    pub fn current() -> Self {
        let username = NSUserName().to_string();
        let mut full_name = NSFullUserName().to_string();
        if full_name.is_empty() {
            full_name = username.clone();
        }
        Self::new(
            unsafe { libc::geteuid() }.to_string(),
            full_name,
            username,
            PathBuf::from(NSHomeDirectory().to_string()),
        )
    }
}
