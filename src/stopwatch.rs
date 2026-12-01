use std::arch::asm;

// Since I'm on Mac with arm64 architecture we cannot use RDTSC which is specific to Intel x86_64
// Apple M1 Max -> ARMv8.5-A (subset)
// MRS X0, CNTVCT_EL0
// MRS: Move to Register from System register. The instruction used to read special-purpose system registers into a general-purpose register.
// X0: The 64-bit destination general purpose register.
// CNTVCT_EL0: Counter-timer Virtual Count register, Exception Level 0
// https://stackoverflow.com/questions/78243037/getting-almost-random-time-stamp-counter-on-arm
// Counter value
// https://support.arm.com/documentation/ddi0601/2026-09/AArch64-Registers/CNTVCT-EL0--Counter-timer-Virtual-Count-Register?lang=en
// Counter frequency
// https://support.arm.com/documentation/ddi0601/2026-09/External-Registers/CNTFRQ--Counter-timer-Frequency?lang=en

#[derive(Debug, Copy, Clone)]
pub struct Stop {
    description: &'static str,
    counter_value: u64
}

impl Stop {
    pub fn new(description: &'static str, counter_value: u64) -> Stop {
        Stop {
            description,
            counter_value
        }
    }
}

#[derive(Debug)]
pub struct Stopwatch<const N: usize> {
    period_ns: u64,
    initial_counter_value: u64,
    stops_count: usize,
    stops: [Stop; N],
}

impl<const N: usize> Stopwatch<N> {
    pub fn new() -> Stopwatch<N> {
        let initial_counter_value = read_clock_value();
        let frequency = read_clock_frequency();

        Stopwatch {
            // 1 second have 1_000_000_000 nanoseconds
            // we divide that by the amount of ticks in a second, so we get the time a single tick
            // takes in ns.
            period_ns: 1_000_000_000 / frequency,
            initial_counter_value,
            stops_count: 0,
            stops: [Stop::new("", 0); N],
        }
    }

    pub fn add_stop(&mut self, description: &'static str) {
        if self.stops_count >= N {
            panic!("stop count exceeded");
        }

        let counter_value = read_clock_value();
        self.stops[self.stops_count] = Stop::new(description, counter_value);
        self.stops_count = self.stops_count + 1;
    }

    pub fn report(&self) {
        if self.stops_count == 0 {
            println!("Call add_stop() to register time");
            return;
        }

        let last_stop = &self.stops[self.stops_count - 1];
        let total_execution_delta = last_stop.counter_value - self.initial_counter_value;
        let total_execution_time_nanoseconds = total_execution_delta * self.period_ns;

        println!("\n\n########################");
        println!("### Stopwatch report ###");
        println!("########################\n");
        for i in 0..self.stops_count {
            let previous_value = if i == 0 {
                self.initial_counter_value
            } else {
                self.stops[i - 1].counter_value
            };
            let stop = &self.stops[i];
            let current_value = stop.counter_value;
            let delta = current_value - previous_value;
            let time_nanoseconds = delta * self.period_ns;
            let time_milliseconds = time_nanoseconds as f64 / 1_000_000.0;
            let time_seconds = time_nanoseconds as f64 / 1_000_000_000.0;
            let percentage_time = (time_nanoseconds as f64 / total_execution_time_nanoseconds as f64) * 100.0;

            println!("#### Stop({}):", stop.description);
            println!("Time (seconds): {}", time_seconds);
            println!("Time (milliseconds): {}", time_milliseconds);
            println!("Time (nanoseconds): {}", time_nanoseconds);
            println!("% Time: {:.2}%", percentage_time);
            println!();
        }

        println!("------------------------------------");
        println!("Total execution time: {}", total_execution_time_nanoseconds);
    }
}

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