#![no_std]
#![no_main]

use core::panic::PanicInfo;

// #[unsafe(no_mangle)]
// pub extern "C" fn _start() -> ! {
//     loop {}
// }

fn kernel_main(boot_info: &'static mut bootloader_api::BootInfo) -> ! {
    loop{}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}