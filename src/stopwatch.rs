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

#[derive(Debug)]
pub struct Stop {
    description: String,
    counter_value: u64
}

#[derive(Debug)]
pub struct Stopwatch {
    frequency: f64, // Clocks per second
    stops: Vec<Stop>,
}

impl Stopwatch {
    pub fn new(stops_capacity: usize) -> Stopwatch {
        let mut initial_value: u64 = 0;
        let mut frequency: u64 = 0;

        unsafe {
            asm!(
                "MRS {v}, CNTVCT_EL0",
                "MRS {f}, CNTFRQ_EL0",
                v = out(reg) initial_value,
                f = out(reg) frequency,
            )
        }

        // Add 1 for the initial stop.
        let mut stops = Vec::with_capacity(stops_capacity + 1);
        stops.push(Stop {
            description: String::new(),
            counter_value: initial_value
        });


        Stopwatch {
            frequency: frequency as f64,
            stops,
        }
    }

    pub fn add_stop(&mut self, description: String) {
        let mut counter_value: u64 = 0;

        unsafe {
            asm!(
                "MRS {v}, CNTVCT_EL0",
                v = out(reg) counter_value,
            )
        }

        self.stops.push(Stop {
            description,
            counter_value
        })
    }

    pub fn report(&self) {
        if self.stops.len() <= 1 {
            println!("Call add_stop() to register time");
            return;
        }

        let first_stop = &self.stops[0];
        let last_stop = &self.stops[self.stops.len() - 1];
        let total_execution_delta = last_stop.counter_value - first_stop.counter_value;
        let total_execution_time = total_execution_delta as f64 / self.frequency;

        println!("\n\n########################");
        println!("### Stopwatch report ###");
        println!("########################\n");
        for (i, stop) in self.stops.iter().enumerate() {
            if i == 0 {
                // First stop is automatically added when the stopwatch is instantiated
                continue;
            }
            let previous_value = self.stops[i - 1].counter_value;
            let current_value = stop.counter_value;
            let delta = current_value - previous_value;
            let time_seconds: f64 = (delta as f64) / self.frequency;
            let time_milliseconds: f64 = time_seconds * 1000.0;
            let percentage_time = (time_seconds / total_execution_time) * 100.0;

            println!("#### Current stop {}:", stop.description);
            println!("Time (seconds): {}", time_seconds);
            println!("Time (milliseconds): {}", time_milliseconds);
            println!("% Time (Seconds): {}%", percentage_time);
            println!();
        }

        println!("------------------------------------");
        println!("Total execution time: {}", total_execution_time);
    }
}