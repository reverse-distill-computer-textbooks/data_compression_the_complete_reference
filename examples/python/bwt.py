"""Block BWT and move-to-front. Educational, not a file format."""
LIMIT = 1024


def check(data):
    if len(data) > LIMIT:
        raise ValueError("block exceeds 1024 bytes")


def forward(data):
    """Sort rotations by bytes, breaking equal-rotation ties by offset."""
    check(data)
    if not data:
        return b"", 0
    order = sorted(range(len(data)), key=lambda i: data[i:] + data[:i])
    return bytes(data[i - 1] for i in order), order.index(0)


def inverse(last, primary):
    check(last)
    if not 0 <= primary < max(1, len(last)):
        raise ValueError("primary row outside block")
    counts = [0] * 256
    ranks = []
    for b in last:
        ranks.append(counts[b])
        counts[b] += 1
    starts = [0] * 256
    for i in range(1, 256):
        starts[i] = starts[i-1] + counts[i-1]
    out = bytearray(len(last))
    row = primary
    for i in range(len(last)-1, -1, -1):
        b = last[row]
        out[i] = b
        row = starts[b] + ranks[row]
    return bytes(out)


def mtf(data, decode=False):
    check(data)
    order = list(range(256))
    out = bytearray()
    for v in data:
        i = v if decode else order.index(v)
        b = order.pop(i)
        order.insert(0, b)
        out.append(b if decode else i)
    return bytes(out)


if __name__ == "__main__":
    last, row = forward(b"banana")
    print(f"Last column: {last.hex()}; primary row: {row}")
    print(f"MTF ranks: {mtf(last).hex()}")
    print(f"Recovered: {inverse(mtf(mtf(last), True), row).decode('ascii')}")
