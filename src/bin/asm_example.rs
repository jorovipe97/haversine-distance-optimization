use std::arch::asm;
use std::hint::black_box;

fn main() {
    let mut counter_value: u64 = 0;
    unsafe {
        asm!(
            "MRS {c}, CNTVCT_EL0",
            c = out(reg) counter_value,
        )
    }
    let res = counter_value / 2;
    black_box(res);
}