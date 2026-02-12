use std::env;
pub trait ServerAddress {
    fn address(&self) -> String;
    fn url(&self) -> String;
}

#[derive(Debug)]
pub struct ServerConfig {
    host: String,
    port: u16,
}

impl ServerAddress for ServerConfig {
    fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
    fn url(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }
}

impl ServerConfig {
    pub fn from_env() -> Self {
        dotenv::dotenv().ok();
        let host = env::var("HOST").unwrap_or_else(|_| "localhost".to_string());
        let port = env::var("SERVER_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()
            .unwrap_or(3000);
        ServerConfig { host, port }
    }
}
