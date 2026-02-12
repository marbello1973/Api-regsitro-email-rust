pub mod delete;
pub mod get;
pub mod patch;
pub mod post;
pub mod put;

pub use get::{find_by_id_handler, find_user_by_email, getall};
pub use post::{loggin_handler, register_user};
pub use put::update_user_password_handler;
