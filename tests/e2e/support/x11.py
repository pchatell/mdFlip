#!/usr/bin/env python3
"""Native window checks that WebDriver cannot do, through libX11 (ctypes).

Usage:
  x11.py titles          print the title of each viewable top-level window
  x11.py close <title>   send WM_DELETE_WINDOW to the windows with that title,
                         the message a window manager sends on the close button
  x11.py blur            take the keyboard focus off every window
  x11.py focused         print the title of the top-level window that has the
                         keyboard focus, nothing when none has it

The e2e runs under xvfb without a window manager, so top-level windows are
direct children of the root window. The structure layouts follow Xlib.h.
"""

import ctypes
import ctypes.util
import sys

IS_VIEWABLE = 2
CLIENT_MESSAGE = 33
NO_EVENT_MASK = 0

Window = ctypes.c_ulong
Atom = ctypes.c_ulong


class XWindowAttributes(ctypes.Structure):
    _fields_ = [
        ("x", ctypes.c_int),
        ("y", ctypes.c_int),
        ("width", ctypes.c_int),
        ("height", ctypes.c_int),
        ("border_width", ctypes.c_int),
        ("depth", ctypes.c_int),
        ("visual", ctypes.c_void_p),
        ("root", Window),
        ("class_", ctypes.c_int),
        ("bit_gravity", ctypes.c_int),
        ("win_gravity", ctypes.c_int),
        ("backing_store", ctypes.c_int),
        ("backing_planes", ctypes.c_ulong),
        ("backing_pixel", ctypes.c_ulong),
        ("save_under", ctypes.c_int),
        ("colormap", ctypes.c_ulong),
        ("map_installed", ctypes.c_int),
        ("map_state", ctypes.c_int),
        ("all_event_masks", ctypes.c_long),
        ("your_event_mask", ctypes.c_long),
        ("do_not_propagate_mask", ctypes.c_long),
        ("override_redirect", ctypes.c_int),
        ("screen", ctypes.c_void_p),
    ]


class XClientMessageEvent(ctypes.Structure):
    _fields_ = [
        ("type", ctypes.c_int),
        ("serial", ctypes.c_ulong),
        ("send_event", ctypes.c_int),
        ("display", ctypes.c_void_p),
        ("window", Window),
        ("message_type", Atom),
        ("format", ctypes.c_int),
        ("data", ctypes.c_long * 5),
    ]


class XEvent(ctypes.Union):
    _fields_ = [("xclient", XClientMessageEvent), ("pad", ctypes.c_long * 24)]


def load_xlib():
    name = ctypes.util.find_library("X11") or "libX11.so.6"
    xlib = ctypes.CDLL(name)
    xlib.XOpenDisplay.restype = ctypes.c_void_p
    xlib.XOpenDisplay.argtypes = [ctypes.c_char_p]
    xlib.XDefaultRootWindow.restype = Window
    xlib.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
    xlib.XQueryTree.argtypes = [
        ctypes.c_void_p,
        Window,
        ctypes.POINTER(Window),
        ctypes.POINTER(Window),
        ctypes.POINTER(ctypes.POINTER(Window)),
        ctypes.POINTER(ctypes.c_uint),
    ]
    xlib.XFetchName.argtypes = [ctypes.c_void_p, Window, ctypes.POINTER(ctypes.c_char_p)]
    xlib.XGetWindowAttributes.argtypes = [
        ctypes.c_void_p,
        Window,
        ctypes.POINTER(XWindowAttributes),
    ]
    xlib.XInternAtom.restype = Atom
    xlib.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
    xlib.XSendEvent.argtypes = [
        ctypes.c_void_p,
        Window,
        ctypes.c_int,
        ctypes.c_long,
        ctypes.POINTER(XEvent),
    ]
    xlib.XSetInputFocus.argtypes = [ctypes.c_void_p, Window, ctypes.c_int, ctypes.c_ulong]
    xlib.XGetInputFocus.argtypes = [
        ctypes.c_void_p,
        ctypes.POINTER(Window),
        ctypes.POINTER(ctypes.c_int),
    ]
    xlib.XSync.argtypes = [ctypes.c_void_p, ctypes.c_int]
    xlib.XFree.argtypes = [ctypes.c_void_p]
    xlib.XFlush.argtypes = [ctypes.c_void_p]
    xlib.XCloseDisplay.argtypes = [ctypes.c_void_p]
    return xlib


def top_level_windows(xlib, display):
    """(window, title) of each viewable child of the root window."""
    root = xlib.XDefaultRootWindow(display)
    root_return, parent_return = Window(), Window()
    children = ctypes.POINTER(Window)()
    count = ctypes.c_uint()
    if not xlib.XQueryTree(
        display,
        root,
        ctypes.byref(root_return),
        ctypes.byref(parent_return),
        ctypes.byref(children),
        ctypes.byref(count),
    ):
        return []
    found = []
    for index in range(count.value):
        window = children[index]
        attributes = XWindowAttributes()
        if not xlib.XGetWindowAttributes(display, window, ctypes.byref(attributes)):
            continue
        if attributes.map_state != IS_VIEWABLE:
            continue
        name = ctypes.c_char_p()
        if xlib.XFetchName(display, window, ctypes.byref(name)) and name.value is not None:
            found.append((window, name.value.decode("utf-8", "replace")))
            xlib.XFree(name)
    if children:
        xlib.XFree(children)
    return found


def close(xlib, display, title):
    """Send WM_DELETE_WINDOW to every window with that title; how many."""
    protocols = xlib.XInternAtom(display, b"WM_PROTOCOLS", 0)
    delete = xlib.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
    sent = 0
    for window, name in top_level_windows(xlib, display):
        if name != title:
            continue
        event = XEvent()
        event.xclient.type = CLIENT_MESSAGE
        event.xclient.window = window
        event.xclient.message_type = protocols
        event.xclient.format = 32
        event.xclient.data[0] = delete
        event.xclient.data[1] = 0  # CurrentTime
        xlib.XSendEvent(display, window, 0, NO_EVENT_MASK, ctypes.byref(event))
        sent += 1
    xlib.XFlush(display)
    return sent


def parent_of(xlib, display, window):
    """The parent of a window, or None for the root window."""
    root_return, parent_return = Window(), Window()
    children = ctypes.POINTER(Window)()
    count = ctypes.c_uint()
    if not xlib.XQueryTree(
        display,
        window,
        ctypes.byref(root_return),
        ctypes.byref(parent_return),
        ctypes.byref(children),
        ctypes.byref(count),
    ):
        return None
    if children:
        xlib.XFree(children)
    if window == root_return.value:
        return None
    return parent_return.value


def focused(xlib, display):
    """Title of the top-level window holding the focus, or None."""
    window, revert = Window(), ctypes.c_int()
    xlib.XGetInputFocus(display, ctypes.byref(window), ctypes.byref(revert))
    root = xlib.XDefaultRootWindow(display)
    current = window.value
    # 0 is None and 1 PointerRoot: no window has the focus.
    if current in (0, 1, root):
        return None
    titles = dict(top_level_windows(xlib, display))
    while current is not None and current not in titles:
        current = parent_of(xlib, display, current)
        if current == root:
            return None
    return titles.get(current)


def blur(xlib, display):
    """Give the focus to no window (None), as when another app has it."""
    revert_to_none = 0
    xlib.XSetInputFocus(display, 0, revert_to_none, 0)  # CurrentTime
    xlib.XSync(display, 0)


def main(argv):
    xlib = load_xlib()
    display = xlib.XOpenDisplay(None)
    if not display:
        print("cannot open the X display (is DISPLAY set?)", file=sys.stderr)
        return 2
    try:
        if argv[1:] == ["titles"]:
            for _, title in top_level_windows(xlib, display):
                print(title)
            return 0
        if argv[1:] == ["blur"]:
            blur(xlib, display)
            return 0
        if argv[1:] == ["focused"]:
            title = focused(xlib, display)
            if title is not None:
                print(title)
            return 0
        if len(argv) == 3 and argv[1] == "close":
            if close(xlib, display, argv[2]) == 0:
                print(f"no window titled {argv[2]!r}", file=sys.stderr)
                return 1
            return 0
        print(__doc__, file=sys.stderr)
        return 2
    finally:
        xlib.XCloseDisplay(display)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
