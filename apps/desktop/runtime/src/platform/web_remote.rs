//! The page's runtime: the server that served it (WebTransport, Connect where UDP is blocked), or
//! its own engine worker; both a [`Runtime`](kitchen_client::Runtime) (kitchen-web's `page`).

pub use kitchen_web::page::{PageLink, Transport};
