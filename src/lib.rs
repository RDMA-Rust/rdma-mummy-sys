#![deny(warnings)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::missing_safety_doc,
    clippy::too_many_arguments,
    clippy::non_canonical_clone_impl
)]
#![allow(unnecessary_transmutes)]

use libc::*;

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

mod mlx5dv;
mod opcode;
mod rdma_cma;
mod types;
mod verbs;

pub use self::mlx5dv::*;
pub use self::opcode::*;
pub use self::rdma_cma::*;
pub use self::types::*;
pub use self::verbs::*;
