"""Run only on the isolated accessibility test bus, never the host."""
import dbus
import os
import time

bus = dbus.bus.BusConnection(os.environ["AT_SPI_BUS_ADDRESS"])
prefix = "org.a11y.atspi."
nodes = {}


def walk(address, path, depth=0):
    obj = bus.get_object(address, path)
    acc = dbus.Interface(obj, prefix + "Accessible")
    props = dbus.Interface(obj, "org.freedesktop.DBus.Properties")
    name = str(props.Get(prefix + "Accessible", "Name"))
    if depth == 1 and name != "accessibility_check":
        return
    nodes[name] = (obj, acc.GetInterfaces(), acc.GetState())
    for addr, child in acc.GetChildren():
        walk(addr, child, depth + 1)


def refresh():
    nodes.clear()
    walk("org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root")


def interface(name, iface):
    obj, interfaces, states = nodes[name]
    assert prefix + iface in interfaces, (name, interfaces)
    return dbus.Interface(obj, prefix + iface)


for _ in range(50):
    refresh()
    if "Document fixture" in nodes:
        break
    time.sleep(0.1)

search = interface("Search fixture", "Text")
doc = interface("Document fixture", "Text")
assert search.GetText(0, -1) == "a😀 é"
assert doc.GetText(0, -1) == "first\n😀second"
assert prefix + "Action" not in nodes["Unavailable action"][1]
assert search.SetCaretOffset(1)
time.sleep(0.2)
assert dbus.Interface(nodes["Search fixture"][0], "org.freedesktop.DBus.Properties").Get(prefix + "Text", "CaretOffset") == 1
assert doc.SetCaretOffset(6)
time.sleep(0.2)
assert dbus.Interface(nodes["Document fixture"][0], "org.freedesktop.DBus.Properties").Get(prefix + "Text", "CaretOffset") == 6
ready = interface("Ready action", "Action")
assert ready.DoAction(0)
for _ in range(30):
    refresh()
    if "Activations: 1" in nodes:
        break
    time.sleep(0.1)
assert "Activations: 1" in nodes, nodes.keys()
print("Private AT-SPI: Unicode and multiline readout, native caret action, disabled semantics, and real button activation passed.")
