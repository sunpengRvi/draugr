#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]
#![reexport_test_harness_main = "test_main"]

mod arch;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main(hartid: usize, _dtb: usize) -> ! {
    if hartid != 0 {
        loop {
            unsafe { core::arch::asm!("wfi") };
        }
    }

    #[cfg(test)]
    {
        test_main();
        arch::sbi::shutdown(true);
    }

    #[cfg(not(test))]
    {
        arch::sbi::console_puts("draugr: kernel initialized\n");
        arch::sbi::shutdown(false);
    }
}

#[cfg(test)]
fn test_runner(tests: &[&dyn Fn()]) {
    arch::sbi::console_puts("draugr: running tests...\n");

    let mut passed: u64 = 0;
    let failed: u64 = 0;

    for test in tests {
        test();
        passed += 1;
    }

    arch::sbi::console_puts("test result: ");
    arch::sbi::console_put_u64(passed);
    arch::sbi::console_puts(" passed, ");
    arch::sbi::console_put_u64(failed);
    arch::sbi::console_puts(" failed, ");
    arch::sbi::console_put_u64(passed + failed);
    arch::sbi::console_puts(" total\n");

    arch::sbi::shutdown(failed == 0);
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    arch::sbi::console_puts("PANIC: ");
    if let Some(loc) = info.location() {
        arch::sbi::console_puts(loc.file());
        arch::sbi::console_puts(":");
        arch::sbi::console_put_u64(loc.line() as u64);
        arch::sbi::console_puts(" ");
    }
    if let Some(msg) = info.message().as_str() {
        arch::sbi::console_puts(msg);
    }
    arch::sbi::console_puts("\n");

    loop {
        unsafe { core::arch::asm!("wfi") };
    }
}

#[test_case]
fn trivial_assertion() {
    assert_eq!(1 + 1, 2);
}
