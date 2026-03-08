#!/usr/bin/env sh

for file in $(cat data/planets/planets.txt);
    do python convert_planet.py "./data/planets/svg/$file.svg";
done

mv data/planets/svg/*.json data/planets/json/
