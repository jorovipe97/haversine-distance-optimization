use std::cell::{RefCell};
use std::rc::Rc;
use crate::profiler::{read_clock_frequency, read_clock_value};

struct ArenaLinkedList<T> {
    nodes: Vec<Node<T>>,
    head: Option<usize>,
}

struct Node<T> {
    value: T,
    next: Option<usize>
}

struct ArenaLinkedListIterator<'a, T> {
    arena: &'a ArenaLinkedList<T>,
    current: Option<usize>,
}

impl<'a, T> Iterator for ArenaLinkedListIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.current {
            Some(current) => {
                let value = self.arena.nodes.get(current);
                match value {
                    Some(node) => {
                        self.current = node.next;
                        Some(&node.value)
                    }
                    None => {
                        None
                    }
                }
            }
            None => {
                None
            }
        }
    }
}

impl<T> ArenaLinkedList<T> {
    fn new() -> ArenaLinkedList<T> {
        ArenaLinkedList {
            nodes: Vec::with_capacity(4), // Up to 4 nested profiles without extra allocation costs.
            head: None,
        }
    }

    fn iter<'a>(&'_ self) -> ArenaLinkedListIterator<'_, T> {
        ArenaLinkedListIterator {
            arena: self,
            current: self.head,
        }
    }

    fn push_front(&mut self, value: T) {
        let new_index = self.nodes.len();

        match self.head {
            None => {
                self.nodes.push(Node { value, next: None });
            }
            Some(old_head_index) => {
                self.nodes.push(Node { value, next: Some(old_head_index) });
            }
        }
        self.head = Some(new_index);
    }
}

struct ProfilerBlockRoot {
    stats: ArenaLinkedList<ProfilerStat>
}

#[derive(Debug)]
struct ProfilerStat {
    initial_value: u64,
    final_value: u64,
}

impl Default for ProfilerBlockRoot {
    fn default() -> Self {
        Self {
            stats: ArenaLinkedList::new(),
        }
    }
}

struct ProfilerManager {
    startup_clock_value: u64,
    clock_frequency_hz: u64,
    clock_period_ns: u64,

    // TODO: Im not sure if we need the ref cell
    block_roots: Vec<Rc<RefCell<ProfilerBlockRoot>>>
}

impl ProfilerManager {
    pub fn new() -> ProfilerManager {
        let clock_frequency_hz = read_clock_frequency();
        let clock_period_ns = 1_000_000_000 / clock_frequency_hz;

        // 4 siblings without extra heap allocations
        let block_roots: Vec<Rc<RefCell<ProfilerBlockRoot>>> = Vec::with_capacity(4);
        ProfilerManager {
            startup_clock_value: read_clock_value(),
            clock_frequency_hz,
            clock_period_ns,
            block_roots,
        }
    }

    pub fn profile_block(&mut self) -> ProfileBlock {
        // Create a new block root
        let root = Rc::new(RefCell::new(ProfilerBlockRoot::default()));

        // Add the root to the list of roots
        self.block_roots.push(Rc::clone(&root));

        ProfileBlock::new(Rc::clone(&root))
    }
}

struct ProfileBlock {
    tracked_stats: Rc<RefCell<ProfilerBlockRoot>>,
    initial_value: u64,
}

impl ProfileBlock {
    pub fn new(tracked_stats: Rc<RefCell<ProfilerBlockRoot>>) -> Self {
        let initial_value = read_clock_value();
        println!("Creating ProfileBlock {initial_value}");
        ProfileBlock {
            tracked_stats,
            initial_value,
        }
    }

    pub fn profile_block(&self) -> ProfileBlock {
        ProfileBlock::new(Rc::clone(&self.tracked_stats))
    }
}

impl Drop for ProfileBlock {
    fn drop(&mut self) {
        let final_value = read_clock_value();
        println!("Dropping ProfileBlock");
        println!("{} -> {}", self.initial_value, final_value);

        let stat = ProfilerStat {
            initial_value: self.initial_value,
            final_value
        };
        let mut tracked_stats = self.tracked_stats.borrow_mut();
        tracked_stats.stats.push_front(stat);
    }
}

#[cfg(test)]
mod tests {
    use crate::profiler::profiler_manager::{ProfileBlock, ProfilerManager};

    #[test]
    fn should_drop() {
        let mut profiler_manager = ProfilerManager::new();
        {
            println!("Outer scope");
            let _outer = profiler_manager.profile_block();

            {
                println!("Inner scope");
                let _inner = _outer.profile_block();
                println!("Inner scope end");
            }

            println!("Outer scope end")
        }

        {
            println!("Sibling scope");
            let _sibling = profiler_manager.profile_block();
            {
                let _sibling_inner = _sibling.profile_block();
                {
                    let _sibling_inner_inner = _sibling_inner.profile_block();
                }
                {
                    let _sibling_inner_inner = _sibling_inner.profile_block();
                }
            }
            println!("Sibling scope end");
        }

        for root in profiler_manager.block_roots.iter() {
            let root_borrow = root.borrow();
            println!();
            println!("Root");
            for block in root_borrow.stats.iter() {
                println!("Block {:?}", block);
            }
        }
    }
}
