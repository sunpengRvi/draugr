use core::arch::asm;

#[inline(always)]
unsafe fn sbi_ecall(eid: usize, fid: usize, a0: usize, a1: usize, a2: usize) -> usize {
    let ret: usize;
    unsafe {
        asm!(
            "ecall",
            in("a7") eid,
            in("a6") fid,
            inlateout("a0") a0 => ret,
            in("a1") a1,
            in("a2") a2,
        );
    }
    ret
}

const UART_BASE: usize = 0x10000000;

pub fn uart_putchar(c: u8) {
    unsafe {
        core::ptr::write_volatile(UART_BASE as *mut u8, c);
    }
}

pub fn console_puts(s: &str) {
    for byte in s.bytes() {
        uart_putchar(byte);
    }
}

pub fn console_put_u64(mut v: u64) {
    if v == 0 {
        uart_putchar(b'0');
        return;
    }
    let mut buf = [0u8; 20];
    let mut i = 0usize;
    while v > 0 {
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        i += 1;
    }
    let mut j = i as isize - 1;
    while j >= 0 {
        uart_putchar(buf[j as usize]);
        j -= 1;
    }
}

pub fn shutdown(success: bool) -> ! {
    unsafe {
        let code = if success { 0 } else { 1 };
        sbi_ecall(0x08, 0, code, 0, 0);
    }
    loop {
        unsafe { asm!("wfi") };
    }
}

#[allow(dead_code)]
pub fn set_timer(stime_value: u64) {
    unsafe {
        sbi_ecall(0x00, 0, stime_value as usize, (stime_value >> 32) as usize, 0);
    }
}
