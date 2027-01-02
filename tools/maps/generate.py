"""Writes content/maps/*.json, and the halls and rooms of the places below (content/halls, content/rooms), then validates them. `python3 tools/maps/generate.py [map ...]`"""
import sys

import interiors
import garden
import muddle
import overworld
import places
import ranch
import understory
import validate


def main(only):
    maps = []
    if not only or "overworld" in only:
        maps.append(overworld.build())
        places.add(maps[0])
    maps += [f() for name, f in {**interiors.ALL, **ranch.ALL, **garden.ALL}.items() if not only or name in only]
    for m in maps: m.save()
    for place in (muddle, understory):
        if not only or place.HALL in only: place.save()
    sys.exit(validate.main())


if __name__ == "__main__":
    main(sys.argv[1:])
