//! Where tcspecial's memory is, from what it answers QUERY_THREADS with.
//!
//! The vehicle says what it has mapped in all and the parts it can tell
//! apart -- its program, the libraries, its first stack, the allocator's
//! heap -- and each thread's stack and what its node built. A [`Breakdown`]
//! puts those together as an operator reads them, each part named, the
//! thread stacks summed, and what is mapped and none of these as "other",
//! so that the parts add up to what is mapped, which is what a lock of
//! everything is held to. Worked out here, once, for every ground program:
//! tcs-moc's Threads window, `tcs-memory`'s baselines and Python's through
//! its bridge.

use tcsprotocol::{NodeId, ProcessMemory, ThreadRole, ThreadStack};

/// The parts of tcspecial's memory, in the order they are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    /// The program's own file: its code, constants and initialised data.
    Code,
    /// Every other file: the C library, the loader, other libraries.
    Libraries,
    /// The first thread's stack.
    MainStack,
    /// Every other thread's stack, as given: tcspecial's own and its
    /// nodes'.
    ThreadStacks,
    /// What the allocator has handed out and not had back: what the nodes
    /// built and what tcspecial keeps.
    HeapInUse,
    /// What the allocator holds free in its heap.
    HeapFree,
    /// Blocks so large the allocator mapped each on its own.
    LargeBlocks,
    /// What is mapped and is none of the above: the guard pages between
    /// stacks, what each thread keeps of its own, the kernel's pages.
    Other,
}

impl Part {
    /// Every part, in the order they are shown.
    pub const ALL: [Part; 8] = [
        Part::Code,
        Part::Libraries,
        Part::MainStack,
        Part::ThreadStacks,
        Part::HeapInUse,
        Part::HeapFree,
        Part::LargeBlocks,
        Part::Other,
    ];

    /// What the part is called where it is shown and written down: a
    /// baseline's keys are these.
    ///
    /// # Returns
    ///
    /// Its name, in lower case with hyphens.
    pub fn name(self) -> &'static str {
        match self {
            Part::Code => "code",
            Part::Libraries => "libraries",
            Part::MainStack => "main-stack",
            Part::ThreadStacks => "thread-stacks",
            Part::HeapInUse => "heap-in-use",
            Part::HeapFree => "heap-free",
            Part::LargeBlocks => "large-blocks",
            Part::Other => "other",
        }
    }

    /// The part a name given by [`Part::name`] is.
    ///
    /// # Arguments
    ///
    /// * `name` - The name.
    ///
    /// # Returns
    ///
    /// The part; `None` for a name no part has.
    pub fn named(name: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.name() == name)
    }
}

/// What one node built, as the ground is told with its thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Built {
    /// Its thread's role: a node's, or a device's link to the ground.
    pub role: ThreadRole,
    /// The node.
    pub node: NodeId,
    /// What of the heap it made as it was built and still holds, in bytes.
    pub bytes: u64,
}

/// Where tcspecial's memory is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breakdown {
    /// Everything mapped, in bytes, which the parts add up to.
    pub mapped: u64,
    /// Each part's size, in bytes, in the order of [`Part::ALL`].
    pub parts: [u64; 8],
    /// What each node built, in the order its thread started; only nodes'
    /// and ground links' threads, each once.
    pub built: Vec<Built>,
}

impl Breakdown {
    /// Puts together what QUERY_THREADS answered.
    ///
    /// # Arguments
    ///
    /// * `memory`  - The process's memory.
    /// * `threads` - Every thread, from every answer it took.
    ///
    /// # Returns
    ///
    /// The breakdown. "Other" is what is mapped beyond the rest, nought
    /// where the rest come to more, which only figures read at different
    /// moments make.
    pub fn of(memory: &ProcessMemory, threads: &[ThreadStack]) -> Breakdown {
        let stacks: u64 = threads
            .iter()
            .filter(|thread| thread.role != ThreadRole::Main)
            .map(|thread| u64::from(thread.stack))
            .sum();
        let mut parts = [0u64; 8];
        parts[Part::Code as usize] = memory.code;
        parts[Part::Libraries as usize] = memory.libraries;
        parts[Part::MainStack as usize] = memory.main_stack;
        parts[Part::ThreadStacks as usize] = stacks;
        parts[Part::HeapInUse as usize] = memory.heap_in_use;
        parts[Part::HeapFree as usize] = memory.heap_free;
        parts[Part::LargeBlocks as usize] = memory.large_blocks;
        let named: u64 = parts.iter().sum();
        parts[Part::Other as usize] = memory.mapped.saturating_sub(named);
        let mut built: Vec<Built> = Vec::new();
        for thread in threads.iter().filter(|thread| thread.role.has_node()) {
            if !built
                .iter()
                .any(|b| b.role == thread.role && b.node == thread.node)
            {
                built.push(Built {
                    role: thread.role,
                    node: thread.node,
                    bytes: u64::from(thread.built),
                });
            }
        }
        Breakdown {
            mapped: memory.mapped,
            parts,
            built,
        }
    }

    /// One part's size.
    ///
    /// # Arguments
    ///
    /// * `part` - The part.
    ///
    /// # Returns
    ///
    /// Its size, in bytes.
    pub fn part(&self, part: Part) -> u64 {
        self.parts[part as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::NO_NODE;

    /// A thread of a role, node, stack and built.
    ///
    /// # Arguments
    ///
    /// * `role`  - Its role.
    /// * `node`  - Its node.
    /// * `stack` - Its stack.
    /// * `built` - What its node built.
    ///
    /// # Returns
    ///
    /// The thread.
    fn thread(
        role: ThreadRole,
        node: u32,
        stack: u32,
        built: u32,
    ) -> ThreadStack {
        ThreadStack {
            role,
            node: if node == u32::MAX {
                NO_NODE
            } else {
                NodeId(node)
            },
            stack,
            deepest: 0,
            built,
        }
    }

    /// The parts add up to what is mapped: the threads' stacks summed but
    /// for the first thread's, which is its own part, and what is left
    /// over is "other". Each node is told once, with what it built.
    #[test]
    fn the_parts_add_up_to_what_is_mapped() {
        let memory = ProcessMemory {
            mapped: 9_000_000,
            code: 2_000_000,
            libraries: 2_500_000,
            main_stack: 270_000,
            heap_in_use: 1_000_000,
            heap_free: 100_000,
            large_blocks: 260_000,
            ..ProcessMemory::default()
        };
        let threads = [
            thread(ThreadRole::Main, u32::MAX, 8_000_000, 0),
            thread(ThreadRole::Commands, u32::MAX, 262_144, 0),
            thread(ThreadRole::Node, 1, 65_536, 40_000),
            thread(ThreadRole::GroundLink, 1, 65_536, 5_000),
            thread(ThreadRole::Node, 1, 65_536, 40_000),
        ];
        let b = Breakdown::of(&memory, &threads);
        assert_eq!(b.part(Part::ThreadStacks), 262_144 + 3 * 65_536);
        assert_eq!(b.parts.iter().sum::<u64>(), 9_000_000);
        assert_eq!(
            b.part(Part::Other),
            9_000_000 - 6_130_000 - 262_144 - 3 * 65_536
        );
        assert_eq!(b.built.len(), 2, "{:?}", b.built);
        assert_eq!(b.built[0].bytes, 40_000);
        assert_eq!(b.built[1].role, ThreadRole::GroundLink);
    }

    /// Every part's name gives it back.
    #[test]
    fn every_part_is_found_by_its_name() {
        for part in Part::ALL {
            assert_eq!(Part::named(part.name()), Some(part));
        }
        assert_eq!(Part::named("heap"), None);
    }
}
