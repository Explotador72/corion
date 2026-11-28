"""Read a PNG and answer the questions the probes ask: where the ink is, and how wide.

Python's stdlib has zlib, so a non-interlaced 8-bit PNG needs no third-party package. The
filters are the five from the specification (None, Sub, Up, Average, Paeth).
"""
import struct
import sys
import zlib


def read(path):
    data = open(path, "rb").read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "not a png"
    pos = 8
    width = height = None
    idat = b""
    while pos < len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            width, height, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
            assert depth == 8 and colour in (2, 6) and interlace == 0, "unsupported png"
            channels = 3 if colour == 2 else 4
        elif kind == b"IDAT":
            idat += chunk
        elif kind == b"IEND":
            break
        pos += 12 + length
    raw = zlib.decompress(idat)
    stride = width * channels
    out = bytearray(width * height * 4)
    previous = bytearray(stride)
    offset = 0
    for y in range(height):
        filt = raw[offset]
        offset += 1
        line = bytearray(raw[offset : offset + stride])
        offset += stride
        if filt == 1:
            for i in range(channels, stride):
                line[i] = (line[i] + line[i - channels]) & 0xFF
        elif filt == 2:
            for i in range(stride):
                line[i] = (line[i] + previous[i]) & 0xFF
        elif filt == 3:
            for i in range(stride):
                left = line[i - channels] if i >= channels else 0
                line[i] = (line[i] + ((left + previous[i]) >> 1)) & 0xFF
        elif filt == 4:
            for i in range(stride):
                left = line[i - channels] if i >= channels else 0
                up = previous[i]
                upleft = previous[i - channels] if i >= channels else 0
                estimate = left + up - upleft
                pa, pb, pc = abs(estimate - left), abs(estimate - up), abs(estimate - upleft)
                predictor = left if pa <= pb and pa <= pc else (up if pb <= pc else upleft)
                line[i] = (line[i] + predictor) & 0xFF
        for x in range(width):
            src = x * channels
            dst = (y * width + x) * 4
            out[dst] = line[src]
            out[dst + 1] = line[src + 1]
            out[dst + 2] = line[src + 2]
            out[dst + 3] = line[src + 3] if channels == 4 else 255
        previous = line
        if channels == 4:
            previous = bytearray(line)
    return width, height, out


def main():
    path = sys.argv[1]
    width, height, pixels = read(path)
    x0, y0, x1, y1 = (int(v) for v in sys.argv[2:6])
    threshold = int(sys.argv[6]) if len(sys.argv) > 6 else 150
    left = width
    right = -1
    for y in range(max(0, y0), min(height, y1)):
        for x in range(max(0, x0), min(width, x1)):
            index = (y * width + x) * 4
            brightness = pixels[index] * 299 + pixels[index + 1] * 587 + pixels[index + 2] * 114
            if brightness // 1000 > threshold:
                left = min(left, x)
                right = max(right, x)
    if right < 0:
        print("no ink")
    else:
        print(f"ink x {left}..{right}  width {right - left + 1}")


if __name__ == "__main__":
    main()
