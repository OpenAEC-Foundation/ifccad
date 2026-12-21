"""UUID projection of the variant F examples. Keep the 0.15 bridge outside IFCX."""

import copy
import secrets
import uuid

import blocks as b
import direct
import flat
import instance as inst

DRAW = b.EX + "drawOrder"
DRAW_SCHEMA = {"value": {"dataType": "Array", "arrayRestrictions": {
    "value": {"dataType": "String"}}}}
DRAWING = "ifccad::drawing"
LAYOUT = "ifccad::layout"
PROFILE = {"uri": "urn:example:ifccad:experiment:uuid"}
MAX = (1 << 32) - 1


class Issuer:
    """One fresh writer per edit. Existing identities are opaque to the writer."""

    def __init__(self, existing=()):
        self.used = {uuid.UUID(name).bytes[:12] for name in existing}
        self.counter = MAX

    def new(self):
        if self.counter == MAX:
            for _ in range(16):
                prefix = bytearray(secrets.token_bytes(12))
                prefix[6] = 0x80 | (prefix[6] & 15)
                prefix[8] = 0x80 | (prefix[8] & 63)
                self.prefix = bytes(prefix)
                if self.prefix not in self.used:
                    break
            else:
                raise ValueError("Could not allocate a fresh prefix")
            self.used.add(self.prefix)
            self.counter = 0
        self.counter += 1
        return str(uuid.UUID(bytes=self.prefix + self.counter.to_bytes(4, "big")))


def address(path, names):
    return "/".join(key if key == "MText" else names[key] for key in path.split("/"))


def remap(graph, names):
    """Preserve text runs, labels and enum strings, even if they look like IDs."""
    for node in graph["data"]:
        node["path"] = address(node["path"], names)
        if "inherits" in node:
            node["inherits"] = {k: names[v] for k, v in node["inherits"].items()}
        if "children" in node:
            node["children"] = b.unique(
                (k if k in ("model", "MText") else names[k], names[v])
                for k, v in node["children"].items())
        attrs = node["attributes"] = b.references(node["attributes"], names)
        for key in (inst.ID, b.EX + "layer", b.EX + "style"):
            if key in attrs:
                attrs[key] = names[attrs[key]]
        if DRAW in attrs:
            attrs[DRAW] = [names[k] for k in attrs[DRAW]]


def ordered_members(node, nodes):
    children = node.get("children", {})
    attrs = node["attributes"]
    if LAYOUT in attrs:
        return [children[str(j)] for j in range(len(children))]
    if b.BLOCK in attrs:
        positions = b.unique((nodes[k]["attributes"].pop(direct.INDEX), k)
                             for k in children.values())
        return [positions[j] for j in range(len(children))]
    return None


class Bridge:
    """Source-specific aliases for restoring a snapshot, never part of its identity."""

    def __init__(self, source):
        flat.occurrences(source)
        nodes = b.index(source)
        issuer = Issuer()
        keys = [k for k in nodes if "/" not in k]
        keys.extend(n["attributes"][inst.ID] for n in nodes.values()
                    if "/" in n["path"] and inst.ID in n["attributes"])
        self.ids = b.unique((key, issuer.new()) for key in keys)
        self.aliases = {v: k for k, v in self.ids.items()}
        self.roles = {}
        self.metadata = {}
        for path, node in nodes.items():
            attrs = node["attributes"]
            if DRAWING in attrs:
                self.metadata[path] = {k: v for k, v in attrs[DRAWING].items()
                                       if k == "profileVersion" or
                                       (k.startswith("next") and k.endswith("Id"))}
            if "children" in node and LAYOUT not in attrs and b.BLOCK not in attrs:
                self.roles[path] = b.unique((v, k) for k, v in node["children"].items())

    def project(self, source):
        graph = copy.deepcopy(source)
        nodes = b.index(graph)
        b.require(graph["schemas"].pop(direct.INDEX) == direct.INDEX_SCHEMA, "drawIndex")
        graph["schemas"][DRAW] = copy.deepcopy(DRAW_SCHEMA)
        graph["imports"][graph["imports"].index(b.PROFILE)] = PROFILE
        for path, node in nodes.items():
            attrs = node["attributes"]
            if path in self.metadata:
                for key in self.metadata[path]:
                    del attrs[DRAWING][key]
            order = ordered_members(node, nodes)
            if order is not None:
                attrs[DRAW] = order
            if "children" in node:
                node["children"] = b.unique(
                    (k if k in ("model", "MText") else v, v)
                    for k, v in node["children"].items())
        remap(graph, self.ids)
        flat.occurrences(graph)
        return graph

    def restore(self, graph):
        """Return to F before materialising CAD. The incoming order drives the result."""
        flat.occurrences(graph)
        source = copy.deepcopy(graph)
        b.require(source["schemas"].pop(DRAW) == DRAW_SCHEMA, "drawOrder schema")
        source["schemas"][direct.INDEX] = copy.deepcopy(direct.INDEX_SCHEMA)
        source["imports"][source["imports"].index(PROFILE)] = b.PROFILE
        remap(source, self.aliases)
        nodes = b.index(source)
        for path, node in nodes.items():
            attrs = node["attributes"]
            if path in self.metadata:
                attrs[DRAWING].update(self.metadata[path])
            children = node.get("children", {})
            if LAYOUT in attrs or b.BLOCK in attrs:
                order = attrs.pop(DRAW)
                b.require(len(order) == len(children) and
                          children == {k: k for k in order}, "Invalid drawOrder")
                if LAYOUT in attrs and children:
                    node["children"] = {str(i): k for i, k in enumerate(order)}
                if b.BLOCK in attrs:
                    for i, key in enumerate(order):
                        nodes[key]["attributes"][direct.INDEX] = i
            elif path in self.roles:
                roles = self.roles[path]
                b.require(children == {(k if k in ("model", "MText") else v): v
                                       for v, k in roles.items()}, "Changed named roles")
                node["children"] = {k: v for v, k in roles.items()}
        return source
