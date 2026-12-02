use std::cell::RefCell;
use std::time::Duration;
use crate::profiler::{read_clock_frequency, read_clock_value};

#[derive(Copy, Clone)]
pub struct NodeId(usize);

struct Node {
    label: &'static str,
    start_clock: u64,
    end_clock: Option<u64>,
    first_edge_from: Option<EdgeId>
}

impl Node {
    fn duration_clocks(&self) -> u64 {
        if let Some(end_time) = self.end_clock {
            end_time - self.start_clock
        } else {
            read_clock_value() - self.start_clock
        }
    }
}

#[derive(Copy, Clone)]
struct EdgeId(usize);

struct Edge {
    from: NodeId,
    to: NodeId,
    next_edge_same_from: Option<EdgeId>,
}

pub struct ProfilerArena {
    clock_period_ns: u64,
    nodes: RefCell<Vec<Node>>,
    edges: RefCell<Vec<Edge>>,
}

// TODO: Check if I should add checks to avoid cycles
impl ProfilerArena {
    pub fn new() -> ProfilerArena {
        let clock_frequency_hz = read_clock_frequency();
        ProfilerArena {
            nodes: RefCell::new(Vec::with_capacity(6)),
            edges: RefCell::new(Vec::with_capacity(6)),
            clock_period_ns: 1_000_000_000 / clock_frequency_hz
        }
    }

    fn begin(&self, parent: Option<NodeId>, label: &'static str) -> NodeId  {
        let node = Node {
            label,
            start_clock: read_clock_value(),
            end_clock: None,
            first_edge_from: None
        };
        let mut nodes = self.nodes.borrow_mut();
        let mut edges = self.edges.borrow_mut();
        let new_id = NodeId(nodes.len());
        nodes.push(node);

        if let Some(parent) = parent {
            // Update edges from parent.
            let edge_id = EdgeId(edges.len());
            let old_first_edge_from = nodes[parent.0].first_edge_from;
            let edge = Edge {
                from: parent,
                to: new_id,
                next_edge_same_from: old_first_edge_from
            };
            edges.push(edge);
            nodes[parent.0].first_edge_from = Some(edge_id);
        }

        new_id
    }

    fn end(&self, node: NodeId) {
        let clock_value = read_clock_value();
        let mut nodes = self.nodes.borrow_mut();
        let node = &mut nodes[node.0];
        node.end_clock = Some(clock_value);
    }

    fn iter_from_node(&self, node_id: NodeId) -> ProfilerArenaIterator<'_> {
        ProfilerArenaIterator::new(self, node_id)
    }

    pub fn root(&self, label: &'static str) -> BlockGuard<'_> {
        let node_id = self.begin(None, label);
        BlockGuard {
            node_id,
            arena: &self,
        }
    }

    pub fn print_report(&self, node_id: NodeId) {
        println!();
        println!();
        println!("###########################");
        println!("###   PROFILER REPORT   ###");
        println!("###########################");

        // TODO: Maybe make it bigger or precalculate capacity?
        let nodes = self.nodes.borrow();
        let mut output = String::with_capacity(1024);
        for item in self.iter_from_node(node_id) {
            let depth = item.depth;
            let parent_node_id_option = item.parent_node_id;
            let current_node_id = item.current_node_id;

            // Printing logic
            let node = &nodes[current_node_id.0];
            let label = node.label;
            let indentation = "    ".repeat(depth);
            let total_time_clocks = node.duration_clocks();
            let total_time_ns = total_time_clocks * self.clock_period_ns;
            let total_time_ms = total_time_ns as f64 / 1_000_000.0;
            let total_time_s = total_time_ns as f64 / 1_000_000_000.0;

            let all_children_duration_clocks = self.compute_all_children_duration_clocks(current_node_id);
            let self_time_clocks = total_time_clocks - all_children_duration_clocks;
            let self_time_ns = self_time_clocks * self.clock_period_ns;
            let self_time_ms = self_time_ns as f64 / 1_000_000.0;
            let self_time_s = self_time_ns as f64 / 1_000_000_000.0;
            let self_time_percentage = (self_time_clocks as f64 / total_time_clocks as f64) * 100.0;

            output.push_str(&indentation);
            output.push_str(&format!("-> {label}\n"));

            output.push_str(&indentation);
            output.push_str(&format!("- Total Time (seconds): {total_time_s}\n"));

            output.push_str(&indentation);
            output.push_str(&format!("- Total Time (milliseconds): {total_time_ms}\n"));

            output.push_str(&indentation);
            output.push_str(&format!("- Total Time (nanoseconds): {total_time_ns}\n"));

            output.push_str(&indentation);
            output.push_str(&format!("- [Self Time] (seconds): {self_time_s} | {self_time_percentage:.2}%\n"));

            output.push_str(&indentation);
            output.push_str(&format!("- [Self Time] (milliseconds): {self_time_ms} | {self_time_percentage:.2}%\n"));

            output.push_str(&indentation);
            output.push_str(&format!("- [Self Time] (nanoseconds): {self_time_ns} | {self_time_percentage:.2}%\n"));

            if let Some(parent_node_id) = parent_node_id_option {
                let parent_node = &nodes[parent_node_id.0];
                let parent_total_time_clocks = parent_node.duration_clocks();
                let percentage_time = (total_time_clocks as f64 / parent_total_time_clocks as f64) * 100.0;
                output.push_str(&indentation);
                output.push_str(&format!("- Percentage of parent ({:.2}%)\n", percentage_time));
            }

            output.push_str("\n");
        }

        println!("{output}");
    }

    /// Computes the duration of all direct children nodes, we do not compute the durations
    /// of childrens of direct childrens recursively because that would sum same spans multiple times.
    fn compute_all_children_duration_clocks(&self, root_node_id: NodeId) -> u64 {
        let nodes = self.nodes.borrow();
        let edges = self.edges.borrow();

        let node = &nodes[root_node_id.0];
        let mut children_durations: u64 = 0;

        let mut current_edge = node.first_edge_from;
        while let Some(edge_id) = current_edge {
            let edge = &edges[edge_id.0];
            let to_node = &nodes[edge.to.0];

            children_durations += to_node.duration_clocks();

            current_edge = edge.next_edge_same_from;
        }

        children_durations
    }
}

struct ProfilerArenaIterator<'arena> {
    arena: &'arena ProfilerArena,
    visited: Vec<bool>,
    stack: Vec<(usize, Option<NodeId>, NodeId)>, // depth level, parent node, current node
}

impl<'arena> ProfilerArenaIterator<'arena> {
    fn new(arena: &'arena ProfilerArena, root_node_id: NodeId) -> Self {
        let nodes = arena.nodes.borrow();
        Self {
            arena,
            visited: vec![false; nodes.len()],
            stack: vec![(0, None, root_node_id)]
        }
    }
}

struct ProfilerArenaIteratorItem {
    depth: usize,
    parent_node_id: Option<NodeId>,
    current_node_id: NodeId,
}

impl Iterator for ProfilerArenaIterator<'_> {
    type Item = ProfilerArenaIteratorItem;
    fn next(&mut self) -> Option<Self::Item> {
        let nodes = self.arena.nodes.borrow();
        let edges = self.arena.edges.borrow();

        while let Some((depth, parent_node_id, node_id)) = self.stack.pop() {
            if self.visited[node_id.0] {
                continue;
            }

            // Iterates all edges of current node, to see child nodes, and put them in the stack.

            let node = &nodes[node_id.0];
            let mut current_edge = node.first_edge_from;
            while let Some(edge_id) = current_edge {
                let edge = &edges[edge_id.0];
                self.stack.push((depth + 1, Some(node_id), edge.to));
                current_edge = edge.next_edge_same_from;
            }

            self.visited[node_id.0] = true;
            return Some(ProfilerArenaIteratorItem {
                depth,
                parent_node_id,
                current_node_id: node_id
            })
        }

        None
    }
}

pub struct BlockGuard<'arena> {
    node_id: NodeId,
    arena: &'arena ProfilerArena,
}

impl<'arena> BlockGuard<'arena> {

    pub fn child(&self, label: &'static str) -> BlockGuard<'_> {
        let node_id = self.arena.begin(Some(self.node_id), label);
        BlockGuard {
            node_id,
            arena: &self.arena,
        }
    }

    pub fn node_id(&self) -> NodeId {
        self.node_id
    }
}

impl Drop for BlockGuard<'_> {
    fn drop(&mut self) {
        self.arena.end(self.node_id);
    }
}

#[cfg(test)]
mod tests {
    use crate::profiler::profiler_arena::ProfilerArena;

    #[test]
    fn profiler() {
        let arena = ProfilerArena::new();

        let root_id = {
            let root = arena.root("root");

            {
                let inner = root.child("inner");

                {
                    let _inner_inner_1 = inner.child("inner_inner_1");
                }

                {
                    let _inner_inner_2 = inner.child("inner_inner_2");
                }
            }

            {
                let _inner_2 = root.child("inner_2");
                let _inner_2_1 = root.child("inner_2_1");
            }

            root.node_id()
        };

        arena.print_report(root_id);
    }
}
