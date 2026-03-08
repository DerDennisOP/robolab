import argparse
import json
from svgelements import *

parser = argparse.ArgumentParser()
parser.add_argument('filename')

filename = parser.parse_args().filename

svg = list(SVG.parse(filename).elements())[3:-3]

scaling_factor = 500 / abs(svg[0].points[0].y - svg[1].points[0].y)

while True:
    if isinstance(svg[0], Polyline):
        svg.pop(0)
    else:
        break


while True:
    skip = 0
    index = 0
    poly_count = 0
    forbit_poly = False

    for x in svg:
        if index < 3:
            if isinstance(x, Path):
                index += 1
            else:
                skip += index + 1
                index = 0
            continue
        elif (index >= 3) and isinstance(x, Polygon):
            if not forbit_poly:
                index += 1
                poly_count += 1
            else:
                skip += index + 1
                forbit_poly = False
                index = 0
                poly_count = 0
            continue

        if (index - poly_count) == 3:
            if isinstance(x, Circle):
                forbit_poly = True
                index += 1
            else:
                forbit_poly = False
                skip += index + 1
                index = 0
                poly_count = 0
        elif (index - poly_count) == 4:
            if isinstance(x, Text):
                index += 1
            else:
                forbit_poly = False
                skip += index + 1
                index = 0
                poly_count = 0

        if (index - poly_count) == 5:
            for j in range(index):
                svg.pop(skip)
            break
    else:
        break


svg = [ x for x in svg if not isinstance(x, Circle) ]

nodes = []
def points_to_int(points):
    out = []
    for p in points:
        out.append([p.x * scaling_factor, p.y * scaling_factor])
    return out

for x in svg:
    if not isinstance(x, Polygon):
        continue

    if x.fill == "#c0392b":
        nodes.append([points_to_int(x.points), 0])
    elif x.fill == "#2980b9":
        nodes.append([points_to_int(x.points), 1])

path_stroke_colors = []

for x in svg:
    if not isinstance(x, Polyline):
        continue

    if str(x.stroke) == "#333333":
        path_stroke_colors.append(x.stroke_width)

path_stroke_colors.sort()
path_stroke_width = str(path_stroke_colors[len(path_stroke_colors) // 2])

edges = []
for x in svg:
    if not isinstance(x, Polyline):
        continue

    if str(x.stroke_width) != path_stroke_width:
        continue

    if "stroke-dashoffset" in dict(x.values).keys():
        continue

    edges.append(points_to_int(x.points))

obstacles = []
for x in svg:
    if not isinstance(x, Polyline):
        continue

    if str(x.stroke) != "#fbfbfb":
        continue

    obstacles.append(points_to_int(x.points))

start = (0, 0)
for i, x in enumerate(svg):
    if not isinstance(x, Polygon):
        continue

    if x.fill != "#333333":
        continue

    if len(x.points) != 4:
        continue

    if not isinstance(svg[i + 1], Text):
        continue

    txt = svg[i + 1].text

    direction = 0
    if txt == "E":
        direction = 90
    elif txt == "S":
        direction = 180
    elif txt == "W":
        direction = 270

    start = (points_to_int(x.points)[0], direction)

gridsize_text = []

for x in svg:
    if (not isinstance(x, Text)) or x.fill != "#a3a3a3":
        gridsize_text = []
        continue

    gridsize_text.append(x)

gridsize_text_rows = (gridsize_text[0].x, gridsize_text[-1].y)
gridsize = [-1, 0]

for x in gridsize_text:
    if x.x == gridsize_text_rows[0]:
        gridsize[1] += 1

    if x.y == gridsize_text_rows[1]:
        gridsize[0] += 1

print(f"Start found: {start[1]}")
print(f"Grid Size: {gridsize[0]} x {gridsize[1]}")
print(f"Nodes found: {len(nodes)}")
print(f"Edges found: {len(edges)}")
print(f"Obstacles found: {len(obstacles)}")

if len(nodes) == 0 or len(edges) == 0:
    print("[WARN] === No Nodes or Edges found on this map ===")

out_dict = {
    "start": start,
    "gridsize": gridsize,
    "nodes": nodes,
    "edges": edges,
    "obstacles": obstacles,
}

out_json = json.dumps(out_dict, indent=4)
filename = ".".join(filename.split(".")[:-1])
with open(f"{filename}.json", "w") as f:
    f.write(out_json)

