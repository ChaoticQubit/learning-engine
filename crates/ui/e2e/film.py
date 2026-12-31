#!/usr/bin/env python3
"""usage: film.py DATA BASE PDF OUT.mp4

Makes a video of marked pages out of a public PDF. It adds the PDF to the
program at BASE, which writes its key to DATA/open.html, draws pencil lines
under words of its first pages and films them one after another with ffmpeg."""
import json
import pathlib
import re
import struct
import subprocess
import sys
import tempfile
import urllib.request

WIDE, TALL = 1080, 1920
STILL, TURN = 2.6, 0.7
# For each page shown: the lines marked, as (line, first word, words), and the
# shade of the pencil. A page with no plan is filmed out of focus.
PLAN = [
    ([(2, 0, 7), (9, 1, 8)], "0x55585f"),
    ([(4, 0, 9)], "0x55585f"),
    ([(6, 2, 4)], "0xb9bbc0"),
    (None, None),
]


def asker(data, base):
    entry = pathlib.Path(data, "open.html").read_text()
    key = re.search(r"key=([0-9a-f]+)", entry).group(1)

    def ask(path, body=None, kind=None):
        request = urllib.request.Request(base + path, data=body)
        request.add_header("authorization", f"Bearer {key}")
        if kind:
            request.add_header("content-type", kind)
        with urllib.request.urlopen(request) as answer:
            return answer.read()

    return ask


def lines_of(words):
    lines = []
    for word in words:
        place = word["place"]
        if lines and abs(lines[-1][-1]["top"] - place["top"]) < 0.006:
            lines[-1].append(place)
        else:
            lines.append([place])
    return lines


def pencil(places, box, shade):
    left, top, wide, tall = box
    x = left + places[0]["left"] * wide
    end = left + places[-1]["right"] * wide
    y = top + max(p["bottom"] for p in places) * tall
    thick = max(3, round((places[0]["bottom"] - places[0]["top"]) * tall * 0.09))
    return f"drawbox=x={x:.0f}:y={y:.0f}:w={end - x:.0f}:h={thick}:color={shade}:t=fill"


def frame(ask, book, page, plan, folder):
    marks, shade = plan
    raw = folder / f"page{page}.png"
    raw.write_bytes(ask(f"/v1/books/{book}/pages/{page}/picture?side=1900"))
    width, height = struct.unpack(">II", raw.read_bytes()[16:24])
    scale = min((WIDE - 80) / width, (TALL - 160) / height)
    wide, tall = int(width * scale) // 2 * 2, int(height * scale) // 2 * 2
    box = ((WIDE - wide) // 2, (TALL - tall) // 2, wide, tall)
    steps = [f"scale={wide}:{tall}", f"pad={WIDE}:{TALL}:{box[0]}:{box[1]}:color=0x7d746a"]
    lines = lines_of(json.loads(ask(f"/v1/books/{book}/pages/{page}"))["words"])
    for line, first, count in marks or []:
        steps.append(pencil(lines[line][first:first + count], box, shade))
    if marks is None:
        steps.append("gblur=sigma=14")
    out = folder / f"frame{page}.png"
    run = ["ffmpeg", "-v", "error", "-y", "-i", str(raw), "-vf", ",".join(steps), str(out)]
    subprocess.run(run, check=True)
    return out


def film(frames, out):
    inputs = []
    for one in frames:
        inputs += ["-loop", "1", "-framerate", "30", "-t", str(STILL), "-i", str(one)]
    graph, last = [], "0:v"
    for at in range(1, len(frames)):
        offset = at * (STILL - TURN)
        graph.append(f"[{last}][{at}:v]xfade=transition=slideleft:duration={TURN}:offset={offset:.2f}[v{at}]")
        last = f"v{at}"
    encode = ["-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-pix_fmt", "yuv420p"]
    run = ["ffmpeg", "-v", "error", "-y", *inputs, "-filter_complex", ";".join(graph)]
    subprocess.run([*run, "-map", f"[{last}]", *encode, out], check=True)


def main():
    data, base, pdf, out = sys.argv[1:]
    ask = asker(data, base.rstrip("/"))
    body = pathlib.Path(pdf).read_bytes()
    added = json.loads(ask("/v1/books?title=Marked%20pages", body, "application/pdf"))
    book = added["book"]["id"]
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        frames = [frame(ask, book, page, plan, folder) for page, plan in enumerate(PLAN)]
        film(frames, out)
    print(book)


if __name__ == "__main__":
    main()
