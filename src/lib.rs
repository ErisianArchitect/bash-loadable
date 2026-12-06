pub mod error;
pub mod ffi;
pub mod fmt;
pub mod macros;
pub mod marker;
pub mod util;
pub mod prelude;
pub mod external;

#[cfg(not(unix))]
compile_error!("Must be targetting a unix system.");
