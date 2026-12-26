use libc::c_int;

// Option levels for rdma_set_option() from <rdma/rdma_cma.h>
pub const RDMA_OPTION_ID: c_int = 0;
pub const RDMA_OPTION_IB: c_int = 1;

// RDMA_OPTION_ID options
/// Type of service (RFC 2474). Takes a `u8`.
pub const RDMA_OPTION_ID_TOS: c_int = 0;
/// Address reuse, similar to `SO_REUSEADDR`. Takes a `c_int`.
pub const RDMA_OPTION_ID_REUSEADDR: c_int = 1;
/// Address family restriction, similar to `IPV6_V6ONLY`. Takes a `c_int`.
pub const RDMA_OPTION_ID_AFONLY: c_int = 2;
/// ACK timeout. Takes a `u8`.
pub const RDMA_OPTION_ID_ACK_TIMEOUT: c_int = 3;

// RDMA_OPTION_IB options
/// InfiniBand path data. Takes an array of `ibv_path_data`.
pub const RDMA_OPTION_IB_PATH: c_int = 1;
