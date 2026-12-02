use haversine_distance::profiler::{ProfilerArena};
fn main() {
    let arena = ProfilerArena::new();

    let root_id_1  = {
        let inner = arena.root("root_1");

        {
            let _inner_inner = inner.child("inner_inner_1");
        }

        {
            let _inner_inner = inner.child("inner_inner_2");
        }

        inner.node_id()
    };

    let root_id_2  = {
        let inner = arena.root("root_2");

        inner.node_id()
    };

    arena.print_report(root_id_1);

    arena.print_report(root_id_2);
}