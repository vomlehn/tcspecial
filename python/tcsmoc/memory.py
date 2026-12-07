"""Where tcspecial's memory is: ``tcsmoc::memory::Breakdown``, called
through ``tcsprotocol._rust``.

The vehicle answers QUERY_THREADS with what it has mapped in all, the parts
of it it can tell apart -- its program, the libraries, its first stack, the
allocator's heap -- and each thread's stack and what its node built. The
breakdown puts these together as an operator reads them, each part named
and the threads' stacks summed, with what is mapped and none of them as
``other``, so that the parts add up to what is mapped, which is what a lock
of everything is held to.
"""

from tcsprotocol import _rust

#: The parts, in the order they are shown, by the names baselines use.
PARTS = ("code", "libraries", "main-stack", "thread-stacks", "heap-in-use",
         "heap-free", "large-blocks", "other")


def breakdown(answer):
    """Where tcspecial's memory is, from what it answered.

    Args:
        answer: Its answer to QUERY_THREADS, as
                :func:`tcsmoc.yamcs_ground.query_threads` gives one, with
                ``threads`` holding every thread.

    Returns:
        A dictionary: ``mapped``, in bytes; ``parts``, each part's name,
        in :data:`PARTS`'s order, mapped to its size in bytes; and
        ``built``, a list of ``(role, node, bytes)``, what each node built,
        its role ``node`` or ``ground link``.

    Raises:
        ValueError: A thread's role is one the mission database has not
                    got.
    """
    mapped, parts, built = _rust.memory.breakdown(
        answer["mapped"], answer["code"], answer["libraries"],
        answer["main_stack"], answer["heap_in_use"], answer["heap_free"],
        answer["large_blocks"],
        [(thread["role"], thread["node"], thread["stack"], thread["built"])
         for thread in answer["threads"]])
    return {"mapped": mapped, "parts": dict(parts), "built": built}
