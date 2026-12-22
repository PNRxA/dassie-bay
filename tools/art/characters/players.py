"""The three player species in eight palettes each."""
from folk import Dino, Hyrax, Seal

LIGHT_BROWN = "brown:0 brown:1.5 brown:2.5 brown:3 brown:3.7"

DINOS = [("grass", "sand", "orange"), ("teal", "sand", "pink"), ("pink", "white", "yellow"), ("purple", "pink:0 pink:1 pink:2 pink:3 pink:3", "teal"),
         ("orange", "yellow:0 yellow:1 yellow:3 white:2 white:3", "red"), ("water", "ice", "yellow"),
         ("red", "sand", "ink:0 ink:1 ink:2 ink:2.5 ink:3"), ("ink:0 stone:1 stone:2 stone:3 stone:4", "white", "purple")]
SEALS = [("stone", "white", "white"), ("ice", "white", "white"), ("brown", "brown:0 brown:2 brown:4 sand:2.5 sand:3", "sand"),
         ("wood:2 white:0 white:1.5 white:2 white:3", "sand:0 sand:1 sand:2.5 sand:3 white:3", "white"),
         ("pink", "white", "white"), ("purple", "purple:0 purple:2 purple:3 white:2 white:3", "white"),
         ("basalt", "stone:0 stone:2 stone:3 stone:4 white:3", "white"), ("teal", "white", "white")]
HYRAXES = [(LIGHT_BROWN, "sand", "yellow"), ("sand:0 wood:3 sand:1 sand:1.5 sand:2", "sand:0 sand:2 sand:3 white:2 white:3", "orange"),
           ("wood", "sand", "yellow"), ("basalt:0 basalt:1.5 basalt:2.5 basalt:3 ink:3", "white", "yellow"),
           ("orange", "sand:0 sand:2 sand:3 white:2 white:3", "yellow"), ("wood:2 white:0 white:1.5 white:2 white:3", "white", "pink"),
           ("pink", "white", "yellow"), ("purple", "purple:0 purple:2 purple:3 white:2 white:3", "yellow")]

PLAYERS = {}
for _name, _cls, _pals in (("dinosaur", Dino, DINOS), ("seal", Seal, SEALS), ("hyrax", Hyrax, HYRAXES)):
    for _i, _p in enumerate(_pals):
        PLAYERS[f"player_{_name}_{_i}"] = _cls(*_p)
