mod stopwatch;
mod profiler_manager;
mod profiler_block;
mod profiler_arena;

pub use stopwatch::Stopwatch;
pub use profiler_block::ProfilerBlockScope;
pub use profiler_arena::ProfilerArena;

use std::arch::asm;

#[inline(always)]
fn read_clock_value() -> u64 {
    let mut clock_value: u64;

    unsafe {
        // by default rust compiler makes very pessimistic assumptions when inlining assembly
        // with options we promise the compiler some behaviors won't happen so it can optimize:

        // nomem: The assembly does not read from or write to memory (registers and immediates only).
        // optimization: Compiler can keep variables cached in registers across the asm! block instead of flushing to RAM.

        // nostack: The assembly does not push, pop, or modify the stack (including the red zone on x86-64/AArch64).
        // optimization: Compiler doesn't need to align the stack pointer or protect the red zone before entering the block.

        // preserves_flags: The assembly does not modify CPU condition flags (like EFLAGS on x86 or NZCV on ARM).
        // optimization: Compiler doesn't have to save/restore flags or re-run comparisons after the asm! block.

        // An ISB (instruction barrier) flushes the pipeline and ensures that the effects of any
        // completed context-changing operation before the ISB are visible to any instruction after
        // the ISB. Instructions from the cache or memory are refetched.
        // https://support.arm.com/documentation/100941/0101/Barriers
        asm!(
        "ISB",
        "MRS {v}, CNTVCT_EL0",
        "ISB",
        v = out(reg) clock_value,
        options(nomem, nostack, preserves_flags),
        )
    }

    clock_value
}

#[inline(always)]
fn read_clock_frequency() -> u64 {
    let mut clock_frequency: u64 = 0;

    unsafe {
        asm!(
        "MRS {f}, CNTFRQ_EL0",
        f = out(reg) clock_frequency,
        options(nomem, nostack, preserves_flags),
        )
    }

    clock_frequency
}