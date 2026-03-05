import argparse
import json
from svgelements import *

parser = argparse.ArgumentParser()
parser.add_argument('filename')

filename = parser.parse_args().filename

svg = list(SVG.parse(filename).elements())[3:-3]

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


svg = [x for x in svg if not isinstance(x, Circle)]


nodes = []
edges = []

def points_to_int(points):
    out = []
    for p in points:
        out.append([p.x, p.y])
    return out

for x in svg:
    if not isinstance(x, Polygon):
        continue

    if x.fill == "#c0392b":
        nodes.append([points_to_int(x.points), 0])
    elif x.fill == "#2980b9":
        nodes.append([points_to_int(x.points), 1])

for x in svg:
    if not isinstance(x, Polyline):
        continue

    if str(x.stroke_width) != "2.6603174603174606":
        continue

    edges.append(points_to_int(x.points))

start = None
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

print(f"Start found: {start[1]}")
print(f"Nodes found: {len(nodes)}")
print(f"Edges found: {len(edges)}")

out_dict = {
    "start": start,
    "nodes": nodes,
    "edges": edges
}

out_json = json.dumps(out_dict, indent=4)
filename = filename.split(".")[0]
with open(f"{filename}.json", "w") as f:
    f.write(out_json)

