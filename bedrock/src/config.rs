#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    Dev,
    Prod,
}

impl Environment {
    pub fn from_env() -> Self {
        match std::env::var("APP_ENV").as_deref() {
            Ok("dev") => Self::Dev,
            Ok("prod") => Self::Prod,
            Ok(other) => panic!("APP_ENV must be 'dev' or 'prod', got '{other}'"),
            Err(_) => panic!("APP_ENV is not set (expected 'dev' or 'prod')"),
        }
    }

    pub fn cdn_root(self) -> &'static str {
        match self {
            Self::Dev => "DEV/",
            Self::Prod => "",
        }
    }
}
