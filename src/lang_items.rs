use crate::sbi::shutdown;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // 新版本的 Rust 中，message() 直接返回 PanicMessage
    let msg = info.message();
    println!("Panicked: {}", msg);
    shutdown()
}
