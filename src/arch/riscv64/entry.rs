use core::arch::naked_asm;

unsafe extern "C" {
    static __bss_start: u8;
    static __bss_end: u8;
    static __stack_top: u8;
}

#[unsafe(naked)]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.entry")]
pub unsafe extern "C" fn _start() -> ! {
    naked_asm!(
        ".option push",
        ".option norelax",
        "    la      gp, __global_pointer$",
        ".option pop",
        "    la      sp, __stack_top",
        "    csrw    sscratch, zero",
        "    la      t0, {trap_entry}",
        "    csrw    stvec, t0",
        "    mv      s0, a0",
        "    mv      s1, a1",
        "    call    {clear_bss}",
        "    mv      a0, s0",
        "    mv      a1, s1",
        "    call    {main}",
        "2:  wfi",
        "    j       2b",
        trap_entry = sym _trap_entry,
        clear_bss = sym clear_bss,
        main = sym crate::kernel_main,
    )
}

unsafe fn clear_bss() {
    let start = core::ptr::addr_of!(__bss_start) as usize;
    let end = core::ptr::addr_of!(__bss_end) as usize;
    if end > start {
        let slice = unsafe { core::slice::from_raw_parts_mut(start as *mut u8, end - start) };
        slice.fill(0);
    }
}

#[unsafe(naked)]
unsafe extern "C" fn _trap_entry() -> ! {
    naked_asm!(
        "    addi    sp, sp, -256",
        "    sd      ra, 8(sp)",
        "    sd      t0, 40(sp)",
        "    sd      t1, 48(sp)",
        "    sd      a0, 80(sp)",
        "    sd      a1, 88(sp)",
        "    csrr    a0, scause",
        "    csrr    a1, sepc",
        "    call    {trap_handler}",
        "2:  wfi",
        "    j       2b",
        trap_handler = sym trap_handler,
    )
}

#[unsafe(no_mangle)]
unsafe extern "C" fn trap_handler(scause: usize, sepc: usize) {
    crate::arch::sbi::console_puts("TRAP scause=");
    crate::arch::sbi::console_put_u64(scause as u64);
    crate::arch::sbi::console_puts(" sepc=");
    crate::arch::sbi::console_put_u64(sepc as u64);
    crate::arch::sbi::console_puts("\n");
    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}
