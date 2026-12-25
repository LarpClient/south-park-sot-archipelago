"""Ikonka etykiet w skrzynkach: sześć kolorowych kółek Archipelago. Rysujemy ją sami (TGA 256x256),
podstawiamy pod ikonę, której gra nigdzie nie używa, i tylko etykiety dostają bazę z tą ikoną."""
import math
import struct

#: baza przedmiotu i ikona, których żaden przedmiot w grze nie używa
ICON_BASE = 343644076
ICON_NAME = "ic_item_lost_ring"
BASES_FIRST, BASES_COUNT, ITEMS_FIRST = 65816, 795, 22376

COLOURS = ((201, 118, 130), (117, 194, 117), (202, 148, 194), (238, 227, 145), (118, 126, 189), (217, 160, 125))


def tga(size: int = 256) -> bytes:
    """Obrazek z przezroczystym tłem, w tym samym formacie co ikony gry (BGRA, od dołu)."""
    middle, ring, radius, edge = size / 2, size * 0.30, size * 0.165, size * 0.028
    spots = [(middle + ring * math.cos(math.radians(60 * i - 90)), middle + ring * math.sin(math.radians(60 * i - 90)))
             for i in range(6)]
    pixels = bytearray(size * size * 4)
    for y in range(size):
        for x in range(size):
            red = green = blue = alpha = 0.0
            for (cx, cy), colour in zip(spots, COLOURS):
                distance = math.hypot(x + 0.5 - cx, y + 0.5 - cy)
                cover = min(1.0, max(0.0, radius - distance + 0.5))
                if not cover:
                    continue
                inside = min(1.0, max(0.0, radius - edge - distance + 0.5))  # 0 = ciemna obwódka
                r, g, b = (20 + (c - 20) * inside for c in colour)
                red, green, blue = red + (r - red) * cover, green + (g - green) * cover, blue + (b - blue) * cover
                alpha += (1 - alpha) * cover
            at = ((size - 1 - y) * size + x) * 4
            pixels[at:at + 4] = bytes((round(blue), round(green), round(red), round(alpha * 255)))
    header = struct.pack("<BBBHHBHHHHBB", 0, 0, 2, 0, 0, 0, 0, 0, size, size, 32, 8)
    return header + bytes(pixels) + bytes(8) + b"TRUEVISION-XFILE.\0"


def _records(table: bytes, first: int, count: int) -> dict:
    return {struct.unpack_from("<I", table, first + 88 * i)[0]: first + 88 * i for i in range(count)}


def with_icon(items: bytes, bases: bytes, tokens: list) -> tuple:
    """(baza przedmiotów, baza wzorów): etykiety `tokens` dostają wzór z naszą ikonką. Wzór to kopia
    ich dotychczasowego (dalej "śmieci"), tylko z nazwą ikony, której nikt inny nie ma."""
    by_item = _records(items, ITEMS_FIRST, struct.unpack_from("<I", items, 44)[0])
    by_base = _records(bases, BASES_FIRST, BASES_COUNT)
    found = [by_item[t] for t in tokens if t in by_item]
    if ICON_BASE not in by_base or not found:
        raise ValueError("brak wzoru na ikonkę w bazie przedmiotów")
    junk = struct.unpack_from("<I", items, by_item[tokens[0]] + 16)[0]
    items, bases = bytearray(items), bytearray(bases)
    target, source = by_base[ICON_BASE], by_base[junk]
    for field in range(1, 22):
        if field != 4:  # pole 4 to nazwa ikony - zostaje nasza
            bases[target + 4 * field:target + 4 * field + 4] = bases[source + 4 * field:source + 4 * field + 4]
    for record in found:
        struct.pack_into("<I", items, record + 16, ICON_BASE)
    return bytes(items), bytes(bases)
