"""Run python assets/make_icon.py with Pillow installed. All outputs sit beside this file."""

from io import BytesIO
from pathlib import Path
import struct

from PIL import Image, ImageChops, ImageDraw, ImageFont


HERE = Path(__file__).resolve().parent
SIZES = (16, 24, 32, 48, 64, 128, 256)
# Coordinates are pixel edges. Hint the glyphs and the split independently for
# each resolution so that verticals never straddle two columns of pixels.
#       top bot  flag stem end   zero L,R   weight  cut  slash  slit top,bottom
METRICS = {
    16: ( 3, 14,   2,  4,   6,      7, 14,    2,    1.8,  0,      8,  9),
    24: ( 4, 21,   4,  7,  10,     12, 21,    3,    2.5,  0,     12, 13),
    32: ( 5, 28,   4,  8,  12,     14, 28,    4,    3.5,  2,     16, 17),
    48: ( 8, 40,   7, 14,  19,     23, 42,    5,    5,    3,     23, 25),
    64: (10, 54,  10, 18,  25,     30, 55,    7,    6,    4,     31, 33),
   128: (21,107,  20, 36,  51,     61,111,   14,   13,    8,     62, 66),
   256: (42,214,  40, 72, 102,    122,222,   28,   26,   16,    125,131),
}


def gradient(n, stops):
    """Piecewise linear vertical shading. Stop positions run from 0 to 1."""
    strip = Image.new("RGB", (1, n))
    draw = ImageDraw.Draw(strip)
    for (a, c0), (b, c1) in zip(stops, stops[1:]):
        lo, hi = round(a*n), round(b*n)
        for y in range(lo, hi):
            t = (y + .5 - lo) / (hi - lo)
            draw.point((0, y), tuple(round(x + (z-x)*t) for x, z in zip(c0, c1)))
    return strip.resize((n, n), Image.Resampling.NEAREST)


def render(size):
    scale = 16 if size <= 64 else 8
    n = size * scale
    top, bot, flag, stem, end, left, right, weight, cut, slash, a, b = METRICS[size]

    def px(x):
        return round(x * scale)

    def box(x, y, r, d):
        return px(x), px(y), px(r)-1, px(d)-1

    def rounded(inset, radius):
        mask = Image.new("L", (n, n))
        ImageDraw.Draw(mask).rounded_rectangle(
            box(inset, inset, size-inset, size-inset), px(radius-inset), 255)
        return mask

    radius = max(3.5, size * .195)
    alpha = rounded(0, radius)
    edge = max(.8, size/128)
    face = gradient(n, [
        (0, (93,94,105)), (.23, (58,59,68)), (.5, (48,48,55)),
        (.72, (52,52,59)), (1, (42,42,49))])
    if size <= 32:
        face = ImageChops.add(face, Image.new("RGB", (n,n), (20,20,24)))
    face.paste((16,16,18), mask=rounded(edge, radius))
    panel = gradient(n, [
        (0, (43,43,50)), (.26, (31,31,36)), (.45, (31,31,36)),
        (.50, (23,23,27)), (.51, (35,35,41)), (.62, (26,26,30)),
        (.83, (26,26,30)), (1, (20,20,24))])
    inset = size/50 if size >= 48 else edge
    face.paste(panel, mask=rounded(inset, radius))

    # An angular 1 with a diagonal flag, followed by a cut-out 0.
    ink = Image.new("L", (n, n))
    def polygon(vertices, value=255):
        # Pillow includes both endpoints of a line. Bias the far edges inward.
        mid_x = (min(x for x,y in vertices) + max(x for x,y in vertices))/2
        mid_y = (min(y for x,y in vertices) + max(y for x,y in vertices))/2
        ImageDraw.Draw(ink).polygon(
            [(px(x)-(x>mid_x), px(y)-(y>mid_y)) for x,y in vertices], value)

    def octagon(x, y, r, d, c, value):
        polygon([(x+c,y), (r-c,y), (r,y+c), (r,d-c),
                 (r-c,d), (x+c,d), (x,d-c), (x,y+c)], value)

    rise = stem-flag
    shoulder = top + (1.7 if size == 16 else weight*1.22)
    polygon([(flag,top+rise), (stem,top), (end,top), (end,bot),
             (stem,bot), (stem,shoulder), (flag,shoulder+rise)])
    octagon(left, top, right, bot, cut, 255)
    inner_cut = cut - weight*.586
    x0, x1 = left+weight, right-weight
    y0, y1 = top+weight, bot-weight
    if slash:
        # Cut two windows instead of overlaying a stroke on the ring. This
        # leaves clean joins at both ends of the diagonal.
        run = slash/2
        drop = run*(y1-y0)/(x1-x0)
        polygon([(x0,y0+inner_cut), (x0+inner_cut,y0),
                 (x1-run,y0), (x0,y1-drop)], 0)
        polygon([(x1,y1-inner_cut), (x1-inner_cut,y1),
                 (x0+run,y1), (x1,y0+drop)], 0)
    else:
        octagon(x0, y0, x1, y1, inner_cut, 0)
    white = gradient(n, [
        (0, (255,255,255)), (.32, (242,242,246)), (.5, (231,231,237)),
        (.51, (242,242,246)), (.75, (242,242,246)), (1, (222,222,232))])
    face.paste(white, mask=ink)
    draw = ImageDraw.Draw(face)
    draw.rectangle(box(0,a,size,b), fill="#08080A")
    if size >= 48:
        # A narrow bevel along the lip of the lower flap.
        lip = (px(inset), px(b), px(size-inset), px(b+size/170))
        strip = face.crop(lip)
        face.paste(ImageChops.add(strip, Image.new("RGB", strip.size, (22,22,24))), lip)
    # Two short hinge barrels seated in dark sockets.
    mid = (a+b)/2
    w, h = max(1,size*.045), max(3,size*.135)
    x = 0 if size == 16 else max(.35, size*.018)
    for l in (x, size-x-w):
        y = mid-h/2
        if size >= 48:
            p = size*.012
            draw.rounded_rectangle(box(l-p,y-p,l+w+p,y+h+p), px(p*1.5), "#08080A")
            draw.rounded_rectangle(box(l,y,l+w,y+h), px(p), "#383840")
            draw.rounded_rectangle(box(l,y+p,l+w,y+h-p), px(p*.6), "#51515C")
            draw.rectangle(box(l+p*.45,y+p,l+w-p*.45,y+p*1.55), "#91919E")
            draw.rectangle(box(l,mid-p*.45,l+w,mid+p*.45), "#25252C")
        else:
            draw.rounded_rectangle(box(l,y,l+w,y+h), px(.35), "#82828F")

    # BOX integrates supersampled coverage and keeps pixel-aligned edges sharp.
    face.putalpha(alpha)
    return face.resize((size, size), Image.Resampling.BOX)


def png_bytes(image):
    buf = BytesIO()
    image.save(buf, "PNG", optimize=True)
    return buf.getvalue()


def make_ico(images):
    header = struct.pack("<HHH", 0, 1, len(images))
    directory = bytearray()
    data = bytearray()
    for size, image in images.items():
        payload = png_bytes(image)
        offset = len(header) + 16*len(images) + len(data)
        directory.extend(struct.pack("<BBBBHHII", size%256, size%256, 0, 0,
                                     1, 32, len(payload), offset))
        data.extend(payload)
    return header + directory + data


def preview(images):
    sheet = Image.new("RGB", (640, 672))
    draw = ImageDraw.Draw(sheet)
    font_file = Path("C:/Windows/Fonts/segoeui.ttf")
    font = ImageFont.truetype(str(font_file), 14) if font_file.exists() else ImageFont.load_default()
    for start, bg, label in [(0, "#202020", "#BCBCC2"), (336, "#F0F0F0", "#57575E")]:
        draw.rectangle((0, start, 639, start+335), bg)
        for x, size in [(160,256), (376,64), (486,32), (580,16)]:
            sheet.paste(images[size], (x-size//2, start+156-size//2), images[size])
            draw.text((x, start+307), f"{size} px", fill=label, font=font, anchor="mm")
    return sheet


def verify(images):
    ico = (HERE/"icon.ico").read_bytes()
    assert struct.unpack_from("<HHH", ico) == (0, 1, len(SIZES))
    pos = 6 + 16*len(SIZES)
    for i, size in enumerate(SIZES):
        w,h,c,r,planes,bpp,length,offset = struct.unpack_from("<BBBBHHII", ico, 6+i*16)
        assert (w or 256, h or 256, c, r, planes, bpp) == (size, size, 0, 0, 1, 32)
        assert offset == pos
        with Image.open(BytesIO(ico[offset:offset+length])) as decoded:
            assert decoded.format == "PNG" and decoded.mode == "RGBA"
            assert decoded.size == (size, size) and decoded.tobytes() == images[size].tobytes()
        pos += length
    assert pos == len(ico)
    raw = (HERE/"icon64.rgba").read_bytes()
    assert len(raw) == 16384 and raw == images[64].tobytes("raw", "RGBA")
    with Image.open(HERE/"icon.ico") as container:
        assert container.ico.sizes() == {(s,s) for s in SIZES}
        for s in SIZES:
            frame = container.ico.getimage((s,s))
            assert all(frame.getpixel((x,y))[3] == 0 for x in (0,s-1) for y in (0,s-1))
        assert container.ico.getimage((64,64)).tobytes() == raw
    with Image.open(HERE/"logo.png") as logo:
        assert logo.mode == "RGBA" and logo.size == (256, 256)
        assert logo.tobytes() == images[256].tobytes()
    print("Verified ICO sizes", SIZES, "and raw RGBA length", len(raw))


if __name__ == "__main__":
    icons = {size: render(size) for size in SIZES}
    (HERE/"logo.png").write_bytes(png_bytes(icons[256]))
    (HERE/"icon.ico").write_bytes(make_ico(icons))
    (HERE/"icon64.rgba").write_bytes(icons[64].tobytes("raw", "RGBA"))
    preview(icons).save(HERE/"preview.png")
    verify(icons)
