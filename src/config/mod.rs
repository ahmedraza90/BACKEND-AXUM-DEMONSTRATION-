#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct Config {
    pub app_name: String,
    pub version: String,
    pub host: String,
    pub port: u16,
    pub environment: Environment,
}

#[derive(Clone, Debug)]
pub enum Environment {
    Development,
    Production,
    Testing,
}

impl Config {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self {
            app_name: "RUST BACKEND SYSTEM USING AXUM".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            host: std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .unwrap_or_else(|_| 3000),
            environment: match std::env::var("ENVIRONEMNT").as_deref() {
                Ok("production") => Environment::Production,
                Ok("testing") => Environment::Testing,
                _ => Environment::Development,
            },
        }
    }

    #[allow(dead_code)]
    pub fn is_development(&self) -> bool {
        matches!(self.environment, Environment::Development)
    }

    #[allow(dead_code)]
    pub fn is_production(&self) -> bool {
        matches!(self.environment, Environment::Production)
    }
}
