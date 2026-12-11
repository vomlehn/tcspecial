"""What the YAML and the XML handlers share, a configuration's and a
simulator file's: the C structures both languages' parts are made of, and
the calling of a Python handler from libtcsmoc-c's ``tcs_yaml_parse``,
``tcs_xml_parse``, ``tcs_sim_yaml_parse`` and ``tcs_sim_xml_parse``.

A handle, to C, is a number this side keeps a Python object under: what a
handler's method returned. It is taken back out when the handle is handed
to the next method, or dropped, so that once a reading ends nothing is
kept. A method that raises :class:`Refused` refuses the file, which the
reader reports at the place it had got to; anything else it raises stops
the reading too, and is raised again once the reading has stopped.
"""

import ctypes

#: Each section's name, by the number C gives it (``TCS_SECTION_``).
SECTIONS = ("gateways", "vehicle", "devices")

#: Each section of a simulator file's settings, by the number C gives it
#: (``TCS_SETTINGS_``).
SETTINGS = ("tcspecial", "tcs-sim", "gateway")


class Refused(ValueError):
    """A configuration refused, by the reader or by a handler, saying why
    and, once the reader has put it there, where."""


class Texts(ctypes.Structure):
    """``tcs_texts``: strings, in the order written."""

    _fields_ = [
        # Each string.
        ("items", ctypes.POINTER(ctypes.c_char_p)),
        # How many.
        ("count", ctypes.c_size_t),
    ]


class Pair(ctypes.Structure):
    """``tcs_pair``: a name and the value written beside it."""

    _fields_ = [
        # The name.
        ("key", ctypes.c_char_p),
        # The value, as written.
        ("value", ctypes.c_char_p),
    ]


class Pairs(ctypes.Structure):
    """``tcs_pairs``: names and values, in the order written."""

    _fields_ = [
        # Each pair.
        ("items", ctypes.POINTER(Pair)),
        # How many.
        ("count", ctypes.c_size_t),
    ]


class Listed(ctypes.Structure):
    """``tcs_listed``: an attribute written as a list."""

    _fields_ = [
        # The attribute.
        ("key", ctypes.c_char_p),
        # Each value, in the order written.
        ("values", Texts),
    ]


class Listeds(ctypes.Structure):
    """``tcs_listeds``: listed attributes, in the order written."""

    _fields_ = [
        # Each listed attribute.
        ("items", ctypes.POINTER(Listed)),
        # How many.
        ("count", ctypes.c_size_t),
    ]


class Handles(ctypes.Structure):
    """``tcs_handles``: handles handed on."""

    _fields_ = [
        # Each handle.
        ("items", ctypes.POINTER(ctypes.c_void_p)),
        # How many.
        ("count", ctypes.c_size_t),
    ]


#: A handler's ``drop``.
DROP = ctypes.CFUNCTYPE(None, ctypes.c_void_p, ctypes.c_void_p)


def callback(parts):
    """The C type of a callback given ``parts``.

    Args:
        parts: The structure of its parts.

    Returns:
        The function pointer type.
    """
    return ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_void_p,
                            ctypes.POINTER(parts),
                            ctypes.POINTER(ctypes.c_void_p))


def text(said):
    """A string from C.

    Args:
        said: The bytes, or None.

    Returns:
        The string, or None.
    """
    return None if said is None else said.decode()


def texts(said):
    """Strings from C.

    Args:
        said: A :class:`Texts`.

    Returns:
        The list of them.
    """
    return [said.items[i].decode() for i in range(said.count)]


def pairs(said):
    """Names and values from C.

    Args:
        said: A :class:`Pairs`.

    Returns:
        The list of ``(name, value)``.
    """
    return [(said.items[i].key.decode(), said.items[i].value.decode())
            for i in range(said.count)]


def listeds(said):
    """Listed attributes from C.

    Args:
        said: A :class:`Listeds`.

    Returns:
        The list of ``(attribute, values)``.
    """
    return [(said.items[i].key.decode(), texts(said.items[i].values))
            for i in range(said.count)]


class Reading:
    """One reading of a file: the objects a handler made, kept by handle,
    and what stopped the reading, where something other than a refusal
    did."""

    def __init__(self, lib):
        """Starts a reading.

        Args:
            lib: libtcsmoc-c.
        """
        #: libtcsmoc-c.
        self.lib = lib
        #: What the handler made, by handle.
        self.made = {}
        #: The handle the next thing made is kept under.
        self.next = 1
        #: What a method raised that was not a refusal, if anything.
        self.raised = None

    def keep(self, value):
        """Keeps what a method made.

        Args:
            value: It.

        Returns:
            Its handle: 0, which is NULL, for None.
        """
        if value is None:
            return 0
        handle = self.next
        self.next += 1
        self.made[handle] = value
        return handle

    def take(self, handle):
        """Takes back what a handle was kept for.

        Args:
            handle: The handle, or None for NULL.

        Returns:
            What it was kept for, or None.
        """
        if not handle:
            return None
        return self.made.pop(handle)

    def handles(self, said):
        """Takes back what each of a list of handles was kept for.

        Args:
            said: A :class:`Handles`.

        Returns:
            The list of what they were kept for.
        """
        return [self.take(said.items[i]) for i in range(said.count)]

    def calling(self, method, parts):
        """Makes a C callback that hands a method its parts.

        Args:
            method: The handler's method.
            parts:  What makes the method's parts from the C structure.

        Returns:
            The callback.
        """
        def called(context, said, made):
            """Hands the method its parts, and keeps what it makes.

            Args:
                context: The C context, which is not used.
                said:    The parts' structure.
                made:    Where the handle goes.

            Returns:
                0, or -1 where the method refused the file or failed.
            """
            del context
            try:
                made[0] = self.keep(method(parts(self, said.contents)))
                return 0
            except Refused as refused:
                self.lib.tcs_handler_refuse(str(refused).encode())
            except BaseException as raised:  # noqa: BLE001
                # Raised again once the reading has stopped: an error in a
                # handler is not the file's fault.
                self.raised = raised
                self.lib.tcs_handler_refuse(
                    f"the handler failed: {raised!r}".encode())
            return -1
        return called

    def dropping(self):
        """Makes the C callback that drops what was never handed on.

        Returns:
            The callback.
        """
        def dropped(context, handle):
            """Forgets what a handle was kept for.

            Args:
                context: The C context, which is not used.
                handle:  The handle.
            """
            del context
            self.take(handle)
        return DROP(dropped)


def parse(parse_name, table_type, slots, text_said, handler):
    """Reads a file's text through a Python handler.

    Args:
        parse_name: The library's function: ``tcs_yaml_parse`` or
                    ``tcs_xml_parse``.
        table_type: The handler table's structure.
        slots:      Each slot of the table, as ``(name, parts structure,
                    what makes the method's parts from it)``.
        text_said:  The file's text.
        handler:    The handler, which has a method for each slot.

    Returns:
        What the handler's ``file`` made.

    Raises:
        OSError: libtcsmoc-c is not built or installed.
        Refused: The file is not in a configuration's shape, or the handler
                 refused it, saying why and where.
    """
    lib = loaded()
    reading = Reading(lib)
    table = table_type()
    # Kept until the reading ends, so that the callbacks stay alive.
    kept = []
    for name, structure, parts in slots:
        function = callback(structure)(
            reading.calling(getattr(handler, name), parts))
        kept.append(function)
        setattr(table, name, function)
    table.drop = reading.dropping()
    made = ctypes.c_void_p()
    read = getattr(lib, parse_name)(text_said.encode(), ctypes.byref(table),
                                    None, ctypes.byref(made))
    if reading.raised is not None:
        raise reading.raised
    if read != 0:
        from tcsprotocol import library

        raise Refused(library.last_error(lib))
    return reading.take(made.value)


#: The library, given the reading functions' types, once loaded.
_loaded = None


def loaded():
    """libtcsmoc-c, with the reading functions given their types.

    Returns:
        The library.

    Raises:
        OSError: It is not built or installed.
    """
    # Imported here, not above: tcsprotocol.library needs
    # tcsprotocol.configuration, which reads through this module.
    from tcsprotocol import library

    global _loaded
    if _loaded is None:
        lib = library.library()
        lib.tcs_handler_refuse.restype = None
        lib.tcs_handler_refuse.argtypes = [ctypes.c_char_p]
        lib.tcs_is_record_list.restype = ctypes.c_int
        lib.tcs_is_record_list.argtypes = [ctypes.c_char_p]
        for name in ("tcs_yaml_parse", "tcs_xml_parse", "tcs_sim_yaml_parse",
                     "tcs_sim_xml_parse"):
            function = getattr(lib, name)
            function.restype = ctypes.c_int
            function.argtypes = [ctypes.c_char_p, ctypes.c_void_p,
                                 ctypes.c_void_p, ctypes.c_void_p]
        _loaded = lib
    return _loaded
