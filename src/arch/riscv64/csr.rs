#[macro_export]
macro_rules! read_csr {
    ($csr:expr) => {{
        let value: usize;
        unsafe {
            core::arch::asm!(concat!("csrr {0}, ", stringify!($csr)), out(reg) value);
        }
        value
    }};
}

#[macro_export]
macro_rules! write_csr {
    ($csr:expr, $value:expr) => {{
        unsafe {
            core::arch::asm!(concat!("csrw ", stringify!($csr), ", {0}"), in(reg) $value);
        }
    }};
}

#[macro_export]
macro_rules! set_csr {
    ($csr:expr, $bits:expr) => {{
        unsafe {
            core::arch::asm!(concat!("csrs ", stringify!($csr), ", {0}"), in(reg) $bits);
        }
    }};
}

#[macro_export]
macro_rules! clear_csr {
    ($csr:expr, $bits:expr) => {{
        unsafe {
            core::arch::asm!(concat!("csrc ", stringify!($csr), ", {0}"), in(reg) $bits);
        }
    }};
}

#[allow(dead_code)]
pub mod sstatus_bits {
    pub const SIE: usize = 1 << 1;
    pub const SPIE: usize = 1 << 5;
    pub const SPP: usize = 1 << 8;
    pub const FS: usize = 0x3 << 13;
    pub const SUM: usize = 1 << 18;
    pub const SD: usize = 1 << 63;
}
