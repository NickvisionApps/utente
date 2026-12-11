use crate::User;
use nix::unistd::Uid;

impl User {
    /// Returns the current user.
    pub fn current() -> Self {
        let Ok(Some(passwd)) = nix::unistd::User::from_uid(Uid::effective()) else {
            return Self::new("", "", "", "");
        };
        let mut full_name = passwd
            .gecos
            .to_string_lossy()
            .split(',')
            .next()
            .unwrap_or_default()
            .to_string();
        if full_name.is_empty() {
            full_name = passwd.name.clone();
        }
        Self::new(passwd.uid.to_string(), full_name, passwd.name, passwd.dir)
    }
}
