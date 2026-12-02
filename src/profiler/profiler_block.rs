use crate::profiler::{read_clock_frequency, read_clock_value};
use std::cell::{RefCell};
use std::rc::Rc;

// TODO: Add unnacounted to report of stat.
// TODO: Optimize when possible
struct ProfilerBlockStat {
    label: &'static str,
    start_time: u64,
    end_time: u64,
    children: Vec<Rc<RefCell<ProfilerBlockStat>>>,
    clock_frequency_hz: u64,
    clock_period_ns: u64,
}

impl ProfilerBlockStat {
    fn new_rc_refcell(label: &'static str) -> Rc<RefCell<ProfilerBlockStat>> {
        let clock_frequency_hz = read_clock_frequency();
        Rc::new(RefCell::new(ProfilerBlockStat {
            label,
            start_time: read_clock_value(),
            end_time: 0,
            children: Vec::with_capacity(4),
            clock_frequency_hz,
            clock_period_ns: 1_000_000_000 / clock_frequency_hz
        }))
    }

    fn print_stats(&self, indents: usize, parent_stats: Option<Rc<RefCell<ProfilerBlockStat>>>) {
        let total_time_clocks = self.end_time - self.start_time;
        let total_time_ns = total_time_clocks * self.clock_period_ns;
        let total_time_ms = total_time_ns as f64 / 1_000_000.0;
        let total_time_s = total_time_ns as f64 / 1_000_000_000.0;
        let label = self.label;
        let prefix = "  ".repeat(indents);

        // Probably should be bigger
        let mut output = String::with_capacity(128);
        output.push_str(&prefix);
        output.push_str(&format!("-> {label}\n"));

        output.push_str(&prefix);
        output.push_str(&format!("- Time (seconds): {total_time_s}\n"));

        output.push_str(&prefix);
        output.push_str(&format!("- Time (milliseconds): {total_time_ms}\n"));

        output.push_str(&prefix);
        output.push_str(&format!("- Time (nanoseconds): {total_time_ns}\n"));

        if let Some(parent_stats) = parent_stats {
            let parent_stats_borrow = parent_stats.borrow();
            let parent_total_time_clocks = parent_stats_borrow.end_time - parent_stats_borrow.start_time;
            let percentage_time = (total_time_clocks as f64 / parent_total_time_clocks as f64) * 100.0;
            output.push_str(&prefix);
            output.push_str(&format!("- Percentage ({:.2}%)\n", percentage_time));
        }

        println!("{output}");
    }
}

// This is disposed when block finished and updates the corresponding stat
pub struct ProfilerBlockScope {
    stat: Rc<RefCell<ProfilerBlockStat>>
}

impl ProfilerBlockScope {
    pub fn new(label: &'static str) -> ProfilerBlockScope {
        ProfilerBlockScope {
            stat: ProfilerBlockStat::new_rc_refcell(label)
        }
    }

    /// Receives the stat object to track this new child
    fn new_child(stat: Rc<RefCell<ProfilerBlockStat>>) -> ProfilerBlockScope {
        ProfilerBlockScope {
            stat
        }
    }

    pub fn block(&self, label: &'static str) -> ProfilerBlockScope {
        let child_stat = ProfilerBlockStat::new_rc_refcell(label);
        let profiler_block_scope = ProfilerBlockScope::new_child(Rc::clone(&child_stat));
        self.stat.borrow_mut().children.push(child_stat);

        profiler_block_scope
    }

    fn mark_end_of_block(&self) {
        self.stat.borrow_mut().end_time = read_clock_value();
    }

    pub fn print_report(&self) {
        self.mark_end_of_block();

        println!();
        println!();
        println!("###########################");
        println!("###   PROFILER REPORT   ###");
        println!("###########################");
        Self::print_scopes_recursive(0, Some(Rc::clone(&self.stat)), None);
    }

    fn print_scopes_recursive(
        indents: usize,
        stat_node: Option<Rc<RefCell<ProfilerBlockStat>>>,
        parent_stat_node: Option<Rc<RefCell<ProfilerBlockStat>>>
    ) {
        if let Some(stat) = stat_node {
            let stat_borrow = stat.borrow();
            stat_borrow.print_stats(indents, parent_stat_node);

            if stat_borrow.children.len() > 0 {
                for child in stat_borrow.children.iter() {
                    ProfilerBlockScope::print_scopes_recursive(
                        indents + 1,
                        Some(Rc::clone(&child)),
                        Some(Rc::clone(&stat))
                    );
                }
            }
        } else {
            return;
        }
    }
}

impl Drop for ProfilerBlockScope {
    fn drop(&mut self) {
        self.mark_end_of_block();
    }
}


#[cfg(test)]
mod tests {
    use crate::profiler::profiler_block::ProfilerBlockScope;

    #[test]
    fn should_print_scopes_recursive() {
        let root_block = ProfilerBlockScope::new("root");

        {
            let inner = root_block.block("inner");

            {
                let _inner_inner = inner.block("inner_inner_1");
            }

            {
                let _inner_inner = inner.block("inner_inner_2");
            }
        }

        {
            let _other_inner = root_block.block("other_inner");
        }

        root_block.print_report();
    }
}
