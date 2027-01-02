"""The soundtrack of Dassie Bay.

One tune, the bay theme, belongs to the whole island. The village sings it outright; every other region has music of its own and
then finds its way to the theme in its own key, metre and voice. Night versions are separate, slower and sparser arrangements.
"""
from sequencer import Track, arp, bass, comp, drum, mel, pad, sec

# --- The bay theme ------------------------------------------------------------------------------------------------------
THEME = "3 5:.5 6:1.5 2' | 1':1.5 5:.5 6:2 | 3 5:.5 6:1.5 1' | 7:1.5 5:.5 3:2 | 4 6:.5 1':1.5 3' | 2':1.5 1':.5 5:2 | 6:.75 5:.25 3 2 5, | 1:3 r"
THEME_TURN = THEME.rsplit("|", 2)[0] + "| 6:.75 5:.25 3 2 7, | 1:1.5 2:.5 3 5"
THEME_SOFT = "3 5:.5 6:2.5 | 1':1.5 5:.5 6:2 | 3 5:.5 6:2.5 | 7:1.5 5:.5 3:2 | 4 6:.5 1':2.5 | 2':1.5 1':.5 5:2 | 6:1.5 5:.5 3 2 | 1:3 r"
THEME_CH = "1maj9 | 4maj7 | 6m9 | 3m7 | 2m9 | 57s 57 | 4maj7 59s | 169"
THEME_TENOR = "5:2 3:2 | 3:3 4 | 5:2 3:2 | 2:3 3 | 4:2 6:2 | 5:2 4:2 | 3:2 4:2 | 5:4"
# in three
THEME3 = "3 5 6 | 2':3 | 1':2 5 | 6:3 | 3 5 6 | 1':3 | 7:2 5 | 3:3 | 4 6 1' | 3':3 | 2':2 1' | 5:3 | 6 5 3 | 2:2 5, | 1:3 | -:2 r"
THEME3_CH = "169 | 1maj9 | 4maj7 | 4maj7 | 6m9 | 6m9 | 3m7 | 3m7 | 2m9 | 2m9 | 57s | 57 | 4maj7 | 59s | 169 | 169"
# in six
THEME6 = "3 5 6:3 2' | 1':3 5 6:2 | 3 5 6:3 1' | 7:3 5 3:2 | 4 6 1':3 3' | 2':3 1' 5:2 | 6:2 5 3 2 5, | 1:5 r"

TRACKS = {}


def add(*a, **k):
    t = Track(*a, **k)
    TRACKS[t.name] = t


# --- Pebble Village: guitar, ocarina, brushes ---------------------------------------------------------------------------
_vil = {
    "guitar": arp("0 1 2 3 2 1 3 2", .5, 52, 71, 4, .52),
    "bass": bass("R:1.5 5:.5 R 5 | R:1.5 5:.5 8 a"),
    "brush": drum("..x...x. | ..x...xo", .5),
    "swish": drum("x.o.x.o.", .55, .5),
    "shaker": drum("x-o-x-o-", .5),
    "kick": drum("x.....o. | x...o...", .45),
}
_vil_bch = "4maj9 | 4m6 | 3m7 | 67b9 | 2m9 | 57s | 1maj9 | 5m7 17"
_vil_b = "1':1.5 7:.5 6 5 | b6:1.5 5:.5 4 2 | 5:3 3:.5 5:.5 | b7:1.5 6:.5 5 3 | 4:1.5 6:.5 1' 3' | 2':3 r | 3':1.5 2':.5 7 5 | 2':1.5 b7:.5 5 3"
_vil_fill = "r:4 | r:2 1':.5 6:.5 5:.5 3:.5 | r:4 | r:2 5:.5 7:.5 2' | r:4 | r:2 5:.5 7:.5 2':.5 5':.5 | r:4 | "
_vil_ep = comp("r x:.5 r:1 x:.5 r", 1, 53, 70, 3, .42)
add("village_day", "F", 92, {
    "A": sec(THEME_CH, {**_vil, "ocarina": mel(THEME), "epiano": _vil_ep}),
    "A2": sec(THEME_CH, {**_vil, "ocarina": mel(THEME_TURN, .8, harm=[-2]), "epiano": _vil_ep, "marimba": mel(_vil_fill + "r:4", .5)}),
    "B": sec(_vil_bch, {**_vil, "clarinet": mel(_vil_b, .76), "epiano": comp("x:1.5 x:.5 r:2", 1, 53, 70, 4, .42), "strings": pad(55, 74, 3, .4)}),
    "A3": sec(THEME_CH, {**_vil, "ocarina": mel(THEME, .8), "clarinet": mel(THEME_TENOR, .55, -1), "strings": pad(57, 76, 3, .42),
                         "epiano": _vil_ep, "marimba": mel(_vil_fill + "r:3 5,:.5 5:.5", .5)}),
}, ["A", "A2", "B", "A3"], swing=.45)

add("village_night", "Db", 66, {
    "A": sec(THEME_CH, {"felt": mel(THEME_SOFT, .6), "epiano": arp("0 2 1:2 | 0 1 3:2", 1, 49, 68, 4, .42, 2.5), "pad": pad(49, 68, 3, .5),
                        "bass": bass("R:3 5", hold=1, vel=.55)}),
    "B": sec("4maj9 | 4m6 | 3m7 | 67b9 | 2m9 | 57s 57 | 1maj9 | 57s", {
        "lowflute": mel("r 6 1':2 | b6:3 5 | 5:4 | r 3 5 b7 | 6:3 r | 1':2 7:2 | 5:4 | r:4", .56), "pad": pad(49, 68, 3, .55),
        "guitar": arp("0 1 2 3 2:2 r:2", .5, 49, 68, 4, .42, 3), "bass": bass("R:4", hold=1, vel=.55),
        "musicbox": mel("r:4 | r:4 | r:2 7:.5 2':.5 5' | r:4 | r:4 | r:4 | r 7:.5 2':.5 3':2 | r:4", .4)}),
    "A2": sec(THEME_CH, {"musicbox": mel(THEME_SOFT, .52, 1), "felt": arp("0 1 2 3 2 1 r:2", .5, 49, 68, 4, .4, 2.5),
                         "pad": pad(49, 68, 3, .5), "bass": bass("R:3 5", hold=1, vel=.55), "lowflute": mel(THEME_TENOR, .38, 0)}),
}, ["A", "B", "A2"], human=.012, tilt=-2)

# --- Sunrise Beach: ukulele, marimba, a whistling somebody ---------------------------------------------------------------
_bea = {
    "ukulele": comp("x o:.5 x o:.5 x:.5 o:.5 | x o:.5 x o:.5 x", 1, 60, 76, 4, .5, .014),
    "bass": bass("R:1.5 5:.5 r:.5 5:.5 8 | R:1.5 5:.5 r:.5 5:.5 a"),
    "shaker": drum("x-ox-ox-x-ox-ox-", .5),
    "drum_lo": drum("x.....o...x.....", .45),
    "drum_hi": drum("....x..x....x.o. | ....x..x....x.xo", .42),
}
_bea_ch = "169 | 169 | 4maj7 | 57 | 3m7 | 6m7 | 2m7 57 | 169"
_bea_a = ("5:.5 6:.5 1':.5 5 6:.5 3 | 5:1.5 3:.5 2 r | 6:.5 1':.5 6:.5 4 6:.5 5 | 2:1.5 4:.5 5 r | 7:.5 5:.5 7:.5 2' 7:.5 5 | "
          "1':1.5 7:.5 6 3 | 4:.5 5:.5 6:.5 1' 7:.5 5 | 1':1.5 6:.5 5 r")
_bea_c = "6:1.5 5:.5 4 6 | 5:3 r | 7:1.5 6:.5 5 7 | 6:3 r | 1':1.5 7:.5 6 1' | 1':1.5 2':.5 1' b6 | 5:2 3 5 | 1':2 2' r"
add("beach_day", "D", 104, {
    "A": sec(_bea_ch, {**_bea, "marimba": mel(_bea_a, .75)}),
    "A2": sec(_bea_ch, {**_bea, "marimba": mel(_bea_a, .75, harm=[-2]), "epiano": pad(54, 72, 3, .4),
              "flute": mel("r:4 | r:2 6:.5 1':.5 2' | 1':2 r:2 | r:2 5:.5 6:.5 7 | r:4 | r:2 3':.5 2':.5 1' | r:4 | r:4", .5)}),
    "B": sec(THEME_CH, {**_bea, "whistle": mel(THEME, .75, 0), "kalimba": arp("0 2 1 3 r 2 r 1", .5, 62, 79, 4, .42)}),
    "C": sec("2m7 | 57 | 3m7 | 6m7 | 4maj7 | 4m6 | 169/5 | 57s", {
        "flute": mel(_bea_c, .72), "guitar": arp("0 1 2 3 1 2 3 2", .5, 54, 72, 4, .48), "bass": bass("R:2 5:2"), "strings": pad(57, 74, 3, .45),
        "shaker": drum("x-o-x-o-", .45), "drum_lo": drum("x.......", .4)}),
    "A3": sec(_bea_ch, {**_bea, "marimba": mel(_bea_a, .75), "flute": mel(_bea_a, .5, 0, late=.005), "strings": pad(57, 74, 3, .38)}),
}, ["A", "A2", "B", "C", "A3"], swing=.2, reverb="room")

_bean_ch = "1maj9 | 6m9 | 4maj9 | 57s 57 | 3m7 | 6m9 | 2m9 59s | 169"
_bean_a = "5 6 1' 5 | 6:3 r | 5:1.5 6:.5 3:2 | 4:2 2:2 | 5 7 2' 7 | 1':3 r | 4 6 1':2 | 5:3 r"
add("beach_night", "B", 70, {
    "A": sec(_bean_ch, {"vibes": mel(_bean_a, .6), "guitar": arp("0 1 2 3 2 1 2 1", .5, 52, 70, 4, .46, 2.5), "pad": pad(51, 69, 3, .5),
                        "bass": bass("R:3 5", vel=.55, hold=1)}),
    "B": sec(THEME_CH, {"ocarina": mel(THEME_SOFT, .55), "guitar": arp("0 1 2 3 r:2", .5, 52, 70, 4, .44, 3), "pad": pad(51, 69, 3, .55),
                        "bass": bass("R:4", vel=.55, hold=1), "celesta": mel(
                            "r:4 | r:3 5':.5 3':.5 | r:4 | r:3 2':.5 7:.5 | r:4 | r:4 | r:4 | r:2 5:.5 1':.5 3'", .4)}),
    "A2": sec(_bean_ch, {"epiano": mel(_bean_a, .55, harm=[-2]), "guitar": arp("0 2 1 3 r:2", .5, 52, 70, 4, .42, 3), "pad": pad(51, 69, 3, .5),
                         "bass": bass("R:4", vel=.5, hold=1)}),
}, ["A", "B", "A2"], human=.012, tilt=-2, swing=.2)

# --- Clover Meadow: a waltz ------------------------------------------------------------------------------------------------
_mea = {"guitar": arp("0 2 1 3 2 1", .5, 53, 71, 4, .48), "pizz": comp("r x x", 1, 55, 70, 3, .4, .004), "bass": bass("R:2 5 | R:3"),
        "shaker": drum("x-o-o-", .42), "triangle": drum("x.. | ... | ... | ...", .5)}
_mea_ch = "1 | 1/3 | 4maj7 | 4maj7 | 2m7 | 2m7 | 57s | 57 | 3m7 | 6m7 | 2m7 | 57 | 1/3 | 4 | 57s | 1"
_mea_a = ("3:.5 4:.5 5 1' | 7:.5 1':.5 5:2 | 6:.5 5:.5 4 1' | 3':2 r | 2':.5 1':.5 6 4 | 1' 6:2 | 5:.5 6:.5 1' 2' | 7:2 r | "
          "5:.5 7:.5 2' 7 | 1':.5 7:.5 6 3 | 4:.5 6:.5 1' 6 | 5:.5 4:.5 2 7, | 1 3 5 | 6:1.5 5:.5 4 | 5 4 2 | 1:2 r")
_mea_bch = "6m | 6m7 | 2m7 | 2m7 | 57 | 57 | 1maj7 | 1maj7 | 4maj7 | 4maj7 | 7m7b5 | 37 | 6m7 | 27/#4 | 57s | 57"
_mea_b = ("3':1.5 2':.5 1' | 7 1' 3 | 4:2 6 | 1':3 | 2':1.5 1':.5 7 | 6 7 2 | 3:2 5 | 7:3 | 1':1.5 7:.5 6 | 5 6 3 | 4 6 2' | "
          "7:2 #5 | 6:2 1' | 2' 1' 6 | 5:3 | 5 6 7")
add("meadow_day", "G", 152, {
    "A": sec(_mea_ch, {**_mea, "flute": mel(_mea_a, .75)}),
    "B": sec(_mea_bch, {**_mea, "clarinet": mel(_mea_b, .72), "strings": pad(55, 74, 3, .45)}),
    "T": sec(THEME3_CH, {**_mea, "flute": mel(THEME3, .75, harm=[-2]), "strings": pad(55, 74, 3, .5),
             "celesta": mel("r:3 | r:1 5':.5 3':.5 2' | r:3 | r 5':.5 3':.5 1' | r:3 | r 3':.5 1':.5 6 | r:3 | r 2':.5 7:.5 5 | r:3 | r 1':.5 6:.5 4 |"
                            "r:3 | r 2':.5 7:.5 5 | r:3 | r:3 | r 5:.5 1':.5 3' | 5':2 r", .42)}),
    "A2": sec(_mea_ch, {**_mea, "flute": mel(_mea_a, .75), "marimba": mel(_mea_a, .5, 0, late=.004), "strings": pad(55, 74, 3, .4)}),
}, ["A", "B", "T", "A2"], meter=3, beat_unit=3)

_mean = {"pad": pad(52, 70, 3, .5), "bass": bass("R:3", hold=1, vel=.52)}
add("meadow_night", "E", 98, {
    "T": sec(THEME3_CH, {**_mean, "celesta": mel(THEME3, .55), "felt": arp("0 1 2 | 3 2:2", 1, 50, 69, 4, .4, 2.2)}),
    "B": sec(_mea_bch, {**_mean, "felt": mel("3':2 1' | 7:3 | 4:2 6 | 1':3 | 2':2 7 | 2:3 | 3:2 5 | 7:3 | 1':2 6 | 5:3 | 4 6 2' | 7:2 #5 | "
                                             "6:3 | 2':2 6 | 5:3 | r:3", .55), "guitar": arp("0 1 2 3 2:1", .5, 50, 69, 4, .4, 2.5)}),
    "T2": sec(THEME3_CH, {**_mean, "ocarina": mel(THEME3, .5), "guitar": arp("0 1 2 3 2 1", .5, 50, 69, 4, .4, 2.2),
              "celesta": mel("r:3 | r:3 | r:3 | r 3' 1' | r:3 | r:3 | r:3 | r 2' 5 | r:3 | r:3 | r:3 | r 2' 5 | r:3 | r:3 | r 5 3' | 5':2 r", .38)}),
}, ["T", "B", "T2"], meter=3, beat_unit=3, human=.012, tilt=-1.5)

# --- Kopje Highlands: interlocking thumb pianos in six, sun on warm stone --------------------------------------------------
_kop = {
    "kalimba": arp("0 2 1 3 2 1 | 0 2 3 1 2 3", 1, 57, 76, 4, .55, 2),
    "marimba": arp("r 2 r 1 r 3 | r 1 r 3 r 2", 1, 52, 69, 4, .42, 1),
    "bass": bass("R:3 r 5:2 | R:3 r 8 a"),
    "shaker": drum("x-ox-o", .52), "drum_lo": drum("x..... | x...o.", .5), "drum_mid": drum("..x..x | ..x.xo", .42), "drum_hi": drum("....o. | .o..x.", .4),
}
_kop_ch = "169 | 169 | 4add9 | 4add9 | 2m7 | 4maj7 | 57s | 57s"
_kop_bch = "6m7 | 6m7 | 4maj7 | 4maj7 | 1/5 | 1/5 | 57s | 57"
_kop_a = "r 5 6 1':2 6 | 5:2 3 5:2 r | r 6 1' 2':2 1' | 6:3 r:3 | r 4 6 1':2 6 | 4:2 5 6:2 r | 5:2 6 1':2 2' | 5:4 r:2"
_kop_b = "3':4 2' 1' | 6:5 r | 3':4 2' 1' | 1':3 6:2 r | 5 6 1' 3':2 1' | 2':3 5:3 | 2':2 1' 6:2 5 | 5:4 r:2"
_kop_r = "5 3 5 6:2 5 | 1':2 6 5:3 | 6 4 6 1':2 6 | 4:2 5 6:3 | 4 2 4 6:2 4 | 6:2 5 4:3 | 5 4 5 1':2 2' | 5:3 r:3"
add("kopje_day", "A", 212, {
    "A": sec(_kop_ch, {**_kop, "ocarina": mel(_kop_a, .74, 1)}),
    "A2": sec(_kop_ch, {**_kop, "ocarina": mel(_kop_a, .74, 1, harm=[-2]), "clap": drum("...x.. | ...x.o", .4), "strings": pad(57, 73, 3, .4)}),
    "B": sec(_kop_bch, {**_kop, "whistle": mel(_kop_b, .7, 1), "strings": pad(57, 73, 3, .45)}),
    "R": sec(_kop_ch, {"kalimba": [arp("0 2 1 3 2 1", 1, 57, 74, 4, .45, 2), mel(_kop_r, .7, 1)], "drum_lo": drum("x..o.. | x...o.", .5),
                       "drum_mid": drum("..x..x | ..x.xo", .42), "shaker": drum("x-ox-o", .5), "bass": bass("R:6")}),
    "T": sec(THEME_CH, {**_kop, "flute": mel(THEME6, .74, 1), "strings": pad(57, 73, 3, .5), "clap": drum("...x..", .35)}),
}, ["A", "A2", "B", "R", "T", "A2"], meter=6, beat_unit=3, reverb="room")

_kopn = {"pad": pad(52, 69, 3, .52), "bass": bass("R:6", hold=1, vel=.55)}
add("kopje_night", "A", 132, {
    "A": sec(_kop_ch, {**_kopn, "kalimba": [arp("0 2 1 3:3 | 0 1 3 2:3", 1, 55, 72, 4, .45, 3), mel(
        "r:6 | r:3 5 6 1' | 2':3 1':3 | r:6 | r:3 4 6 1' | 6:6 | r:3 5 6 2' | 5:6", .55, 1)]}),
    "B": sec(_kop_bch, {**_kopn, "lowflute": mel("3':4 2' 1' | 6:6 | 3':4 2' 1' | 6:5 r | 5 6 1' 3':3 | 2':3 5:3 | 2':3 1':3 | 5:5 r", .55, 0),
                        "kalimba": arp("0 r 2 1 r:2", 1, 55, 72, 4, .42, 3), "drum_lo": drum("x.....|......", .3)}),
    "T": sec(THEME_CH, {**_kopn, "kalimba": mel(THEME6, .58, 1), "guitar": arp("0 1 2 3 2 1", 1, 52, 69, 4, .38, 2.5)}),
    "T2": sec(THEME_CH, {**_kopn, "lowflute": mel(THEME6, .5, 0), "kalimba": arp("0 1 2 3 r:2", 1, 60, 77, 4, .4, 3)}),
}, ["A", "B", "T", "T2"], meter=6, beat_unit=3, human=.012, tilt=-1.5)

# --- Fern Vale: marimba undergrowth, ocarina calls, hand drums ----------------------------------------------------------------
_jun = {
    "marimba": arp("0 2 1 3 r 2 3 1 | 0 2 1 3 r 1 2 r", .5, 52, 71, 4, .55, 1),
    "bass": bass("R:1.5 R:.5 r 5:.5 8:.5 | R:1.5 R:.5 r 5:.5 a:.5"),
    "drum_lo": drum("x..x......x..... | x..x......x..o..", .5), "drum_mid": drum("......x.....x.x. | ......x.....x.xo", .4),
    "drum_hi": drum("..o..o....o..o.. | ..o..o..x.o..o..", .32), "shaker": drum("x-o-x-o-x-o-x-o-", .42),
    "block": drum("............o... | ....o.......o.o.", .3),
}
_jun_ch = "1m9 | 1m9 | 47 | 47 | 1m9 | b7maj7 | 47 | 5m7"
_jun_a = ("r:.5 5:.5 b7:.5 1':1.5 b7 | 5:1.5 4:.5 b3:2 | r:.5 4:.5 6:.5 1':1.5 2' | b3':1.5 1':.5 6:2 | r:.5 5:.5 b7:.5 2':1.5 1' | "
          "b7:1.5 6:.5 4:2 | 6:.5 1':.5 b3':.5 1':1.5 6 | b7:1.5 5:.5 4:2")
_jun_b = "5:1.5 b7:.5 2':2 | 1':1.5 6:.5 4:2 | b3':1.5 2':.5 1' b7 | 5:3 r | 5:1.5 b7:.5 2' b3' | 4':2 2':2 | b7 1' 2' 4' | 2' 1':.5 b6:.5 7:2"
_jun_bch = "b3maj7 | 47 | 1m7 | 1m7 | b3maj7 | b7add9 | 5m7 | 57b9"
add("jungle_day", "E", 104, {
    "A": sec(_jun_ch, {**_jun, "ocarina": mel(_jun_a, .74)}),
    "A2": sec(_jun_ch, {**_jun, "ocarina": mel(_jun_a, .74), "strings": pad(55, 72, 3, .45), "kalimba": mel(
        "r:4 | r:2 5:.5 b7:.5 5:.5 4:.5 | r:4 | r:2 6:.5 1':.5 6:.5 4:.5 | r:4 | r:2 4:.5 6:.5 b7:.5 2':.5 | r:4 | r:2 5:.5 b7:.5 2'", .5, 1)}),
    "B": sec(_jun_bch, {**_jun, "flute": mel(_jun_b, .74), "strings": pad(55, 72, 3, .5)}),
    "T": sec(THEME_CH, {**_jun, "ocarina": mel(THEME, .74), "vibes": pad(55, 72, 3, .4), "strings": pad(55, 72, 3, .42)}, key="G"),
}, ["A", "A2", "B", "T", "A2"], swing=.15, gains={"ocarina": 1.05})

_junn = {"pad": pad(50, 68, 3, .55), "bass": bass("R:4", hold=1, vel=.55), "drum_lo": drum("x......o | ........", .34)}
add("jungle_night", "E", 70, {
    "A": sec(_jun_ch, {**_junn, "kalimba": arp("0 2 1 3 r:2 | 0 1 3 r:2.5", .5, 55, 74, 4, .42, 3),
             "lowflute": mel("r 5 b7:.5 1':1.5 | - b7 5:2 | r:4 | r 6 b3':2 | 2':3 1' | b7:2 4:2 | 6:4 | r:4", .56)}),
    "B": sec(_jun_bch, {**_junn, "vibes": mel("5:1.5 b7:.5 2':2 | 1':1.5 6:.5 4:2 | b3':2 1':2 | 5:4 | 5:1.5 b7:.5 2':2 | 4':2 2':2 | b7:2 2':2 | 7:4", .5),
             "kalimba": arp("0 r 2 r 1 r 3 r", .5, 55, 74, 4, .38, 3)}),
    "T": sec(THEME_CH, {**_junn, "lowflute": mel(THEME_SOFT, .54), "kalimba": arp("0 1 2 3 r:2", .5, 55, 74, 4, .4, 3)}, key="G"),
}, ["A", "B", "T"], human=.012, tilt=-2, swing=.15, echo=(1.5, .35, .2, ("kalimba",)))

# --- Whisper Woods: felt piano and clarinet between birches --------------------------------------------------------------------
_woo_ch = "1m9 | 47 | b7maj7 | b3maj7 | b6maj7 | b3maj7/5 | 2m7b5 | 57s 57"
_woo_a = "5 1':.5 2':.5 b3':2 | 1':1.5 6:.5 4:2 | 2':1.5 1':.5 b7:2 | 5:3 r | 1':1.5 b7:.5 b6 5 | b7:1.5 5:.5 b3:2 | 4 b6:.5 1':1.5 2' | 1':2 7:2"
_woo = {"felt": arp("0 1 2 3 2 1 3 1", .5, 50, 69, 4, .46, 1.8), "bass": bass("R:3 5", vel=.6), "swish": drum("x.o.x.o.", .4, .5)}
_woo_cch = "4m9 | 1m9 | 4m9 | 57s"
_woo_c = "r 5' 4' 1' | b3':2 2':2 | r 5' 4' 1' | 2':3 r"
add("woods_day", "D", 80, {
    "A": sec(_woo_ch, {**_woo, "clarinet": mel(_woo_a, .7)}),
    "T": sec(THEME_CH, {**_woo, "flute": mel(THEME, .68), "strings": pad(53, 72, 3, .5), "guitar": arp("r 3 r 2 r 3 r 1", .5, 57, 74, 4, .36)}, key="F"),
    "A2": sec(_woo_ch, {**_woo, "clarinet": mel(_woo_a, .7), "flute": mel(
        "r:4 | r:2 1':.5 b3':.5 4' | r:4 | r:2 b7:.5 2':.5 5 | r:4 | r:2 5:.5 b7:.5 b3' | r:4 | r:4", .5), "strings": pad(53, 72, 3, .48)}),
    "C": sec(_woo_cch, {**_woo, "celesta": mel(_woo_c, .45), "strings": pad(53, 72, 3, .5)}),
}, ["A", "T", "A2", "C"], swing=.1, gains={"felt": .6, "guitar": 1.4})

_woon = {"pad": pad(49, 66, 3, .52), "bass": bass("R:4", hold=1, vel=.5)}
add("woods_night", "D", 60, {
    "A": sec(_woo_ch, {**_woon, "felt": [
        mel("5:1.5 1':.5 b3':2 | 1':1.5 6:.5 4:2 | 2':2 b7:2 | 5:4 | 1':1.5 b7:.5 b6 5 | b7:2 b3:2 | 4 b6:.5 1':2.5 | 1':2 7:2", .55),
        arp("r 0 1 2 | r 1 2 r", 1, 48, 65, 3, .32, 2)]}),
    "T": sec(THEME_CH, {**_woon, "lowflute": mel(THEME_SOFT, .5), "guitar": arp("0 1 2 3 r:2", .5, 50, 67, 4, .38, 3)}, key="F"),
    "C": sec(_woo_cch, {**_woon, "celesta": mel(_woo_c, .4), "felt": arp("0 1 2:2", 1, 48, 65, 3, .34, 2)}),
}, ["A", "T", "C"], human=.014, tilt=-2)

# --- Seal Skerries: glass and music box, wide lydian air ----------------------------------------------------------------------
_ice_ch = "1maj9 | 1maj9 | 2/1 | 2/1 | 3m7 | 3m7 | 6m9 | 6m9 | 4maj9 | 4maj9 | 3m7 | 3m7 | 2m9 | 2m9 | 57s | 57"
_ice_a = "3':2 2' | 5:3 | #4':2 2' | 6:3 | 5':2 2' | 7:3 | 3':2 7 | 1':3 | 5' 3' 1' | 6:3 | 5 7 2' | 3':3 | 1':2 6 | 4:3 | 5 1' 2' | 5:3"
_ice = {"felt": arp("0 2 1 3 2 1", .5, 53, 72, 4, .42, 2), "bass": bass("R:3 | 5:3", vel=.58, hold=1), "glass": pad(58, 75, 3, .5)}
add("ice_day", "Bb", 112, {
    "A": sec(_ice_ch, {**_ice, "celesta": mel(_ice_a, .68), "shaker": drum("x-o-o-", .3)}),
    "T": sec(THEME3_CH, {**_ice, "flute": mel(THEME3, .66, 1), "strings": pad(55, 74, 3, .42), "musicbox": arp("r 2 r 3 r 1", .5, 74, 91, 4, .36, 2),
             "shaker": drum("x-o-o-", .34), "triangle": drum("x.. | ... | ... | ...", .5)}),
    "A2": sec(_ice_ch, {**_ice, "celesta": mel(_ice_a, .68), "strings": pad(55, 74, 3, .42), "shaker": drum("x-o-o-", .34),
              "flute": mel("r:3 | r 1' 3' | 2':3 | r:3 | r:3 | r 5 7 | 5:3 | r:3 | r:3 | r 3' 1' | 7:3 | r:3 | r:3 | r 6 1' | 1':3 | 7:3", .45, 1)}),
}, ["A", "T", "A2"], meter=3, beat_unit=3, reverb="hall", tilt=1, gains={"felt": .5})

_icen = {"glass": pad(55, 72, 3, .5), "bass": bass("R:3", hold=1, vel=.5), "pad": pad(50, 67, 3, .42)}
add("ice_night", "Bb", 78, {
    "A": sec(_ice_ch, {**_icen, "musicbox": mel(_ice_a, .52)}),
    "T": sec(THEME3_CH, {**_icen, "felt": mel(THEME3, .52, 1), "musicbox": arp("0 2 3 | r:3", 1, 70, 87, 4, .34, 2)}),
}, ["A", "T"], meter=3, beat_unit=3, reverb="hall", human=.014, tilt=-1)

# --- Emberpeak: low guitar, clarinet, slow hand drums by the forge --------------------------------------------------------------
_emb_ch = "1m9 | 1m9 | b6maj7 | b7add9 | 4m9 | 1m7 | b6maj7 | 57s 57"
_emb_a = "5 b7:.5 1':1.5 5 | b3':1.5 2':.5 1':2 | 1':1.5 b7:.5 5 b3 | 4:1.5 5:.5 4 2 | 4 b6:.5 1':1.5 5 | b3:3 r | b3:.5 5:.5 b6 1' b3' | 2':2 7:2"
_emb = {"guitar": arp("0 1 2 3 r 2 1 2 | 0 1 2 3 2 3 1 2", .5, 50, 68, 4, .55, 1.6), "bass": bass("R:1.5 R:.5 5 8 | R:1.5 R:.5 5 a"),
        "drum_lo": drum("x.....x.o....... | x.....x.o.....o.", .5), "drum_mid": drum("....x.......x..o | ....x.......x.o.", .4),
        "shaker": drum("x-o-x-o-x-o-x-o-", .34)}
add("ember_day", "C", 90, {
    "A": sec(_emb_ch, {**_emb, "clarinet": mel(_emb_a, .74)}),
    "T": sec(THEME_CH, {**_emb, "lowflute": mel(THEME, .76), "strings": pad(53, 71, 3, .5), "marimba": arp("0 2 1 2", 1, 51, 67, 3, .4)}, key="Eb"),
    "C": sec("1m7 | 1m7 | 4m7 | 4m7 | b6maj7 | b7add9 | 1m9 | 57s", {**_emb, "kalimba": mel(
        "1:.5 b3:.5 5 b7:.5 5:1.5 | 4:.5 b3:.5 1:3 | 1:.5 4:.5 b6 1':.5 b6:1.5 | 5:.5 4:.5 b3:3 | b3:.5 5:.5 b6 1':.5 5:1.5 | 4:.5 2:.5 4 b7:2 | "
        "5 b7:.5 2':1.5 1' | 5:3 r", .66, 1)}),
    "A2": sec(_emb_ch, {**_emb, "clarinet": mel(_emb_a, .74), "strings": pad(53, 71, 3, .5), "marimba": mel(
        "r:4 | r:2 5:.5 b7:.5 5 | r:4 | r:2 2:.5 4:.5 b7 | r:4 | r:2 5:.5 b7:.5 1' | r:4 | r:4", .5)}),
}, ["A", "T", "C", "A2"], swing=.2)

_embn = {"pad": pad(49, 66, 3, .54), "bass": bass("R:4", hold=1, vel=.57)}
add("ember_night", "C", 64, {
    "A": sec(_emb_ch, {**_embn, "guitar": [
        mel("5 b7:.5 1':2.5 | b3':1.5 2':.5 1':2 | 1':2 5 b3 | 4:3 r | 4 b6:.5 1':2.5 | b3:4 | b3 b6 1' b3' | 2':2 7:2", .58),
        arp("r 0 1 2 | r 1 0 r", 1, 48, 64, 3, .34, 2)], "drum_lo": drum("x....... | x.....o.", .32)}),
    "T": sec(THEME_CH, {**_embn, "lowflute": mel(THEME_SOFT, .54), "guitar": arp("0 1 2 3 2:2 r:2", .5, 50, 67, 4, .42, 3)}, key="Eb"),
    "C": sec("4m9 | 1m9 | b6maj7 | 57s", {**_embn, "kalimba": mel("r 5 b6 1' | b3:4 | r 5 1' b3' | 2':4", .46, 1),
                                         "guitar": arp("0 1 2:3", .5, 48, 64, 3, .36, 4)}),
}, ["A", "T", "C"], human=.012, tilt=-2.5)

# --- Moonlit Lagoon: electric piano in slow six; at night the lagoon itself sings ------------------------------------------------
_lag_ch = "1maj9 | 3m7 | 4maj9 | 4m6 | 1maj9/3 | b3dim7 | 2m9 | 57s"
_lag_a = "5:3 3':2 2' | 2':3 7:3 | 1':2 7 6:3 | b6:4 5:2 | 5:3 3':2 5' | b3':3 1':3 | 4':2 3' 1':3 | 2':4 r:2"
_lag_cch = "4maj9 | 3m7 | 2m9 | 1maj9 | 4maj9 | 3m7 | b6maj7 | b7add9"
_lag_c = "6:3 1':3 | 2':5 r | 4':3 3':2 1' | 7:5 r | 6:3 3':3 | 2':3 7:3 | 1':3 b3':3 | 4':3 2':3"
_lag = {"epiano": arp("0 1 2 3 2 1", 1, 51, 70, 4, .48, 2), "bass": bass("R:6 | R:3 5:3", vel=.6, hold=1), "pad": pad(53, 70, 3, .45),
        "shaker": drum("x-o-o-", .28)}
add("lagoon_day", "Ab", 154, {
    "A": sec(_lag_ch, {**_lag, "vibes": mel(_lag_a, .66)}),
    "T": sec(THEME_CH, {**_lag, "ocarina": mel(THEME6, .66, 1), "guitar": arp("r 2 r 3 r 1", 1, 60, 77, 4, .36, 2)}),
    "C": sec(_lag_cch, {**_lag, "lowflute": mel(_lag_c, .64), "strings": pad(56, 74, 3, .45)}),
    "A2": sec(_lag_ch, {**_lag, "vibes": mel(_lag_a, .66), "oohs": pad(56, 72, 3, .38)}),
}, ["A", "T", "C", "A2"], meter=6, beat_unit=3, reverb="hall")

_lagn = {"oohs": pad(53, 70, 3, .46), "bass": bass("R:6", hold=1, vel=.56), "epiano": arp("0 1 2 3:3 | 0 2 3 1:3", 1, 51, 70, 4, .4, 3)}
add("lagoon_night", "Ab", 118, {
    "T": sec(THEME_CH, {**_lagn, "celesta": mel(THEME6, .55, 1), "glass": pad(60, 77, 2, .4)}),
    "A": sec(_lag_ch, {**_lagn, "vibes": mel(_lag_a, .52), "musicbox": mel(
        "r:6 | r:3 5' 2' 7 | r:6 | r:6 | r:6 | r:6 | r:6 | r:3 5 1' 2'", .36)}),
    "C": sec(_lag_cch, {**_lagn, "lowflute": mel(_lag_c, .54), "celesta": arp("r:3 1 2 3 | r:6", 1, 72, 90, 4, .32, 2)}),
    "T2": sec(THEME_CH, {**_lagn, "ocarina": mel(THEME6, .52, 1), "celesta": arp("0 2 3 r:3", 1, 72, 90, 4, .32, 2), "glass": pad(60, 77, 2, .4)}),
}, ["T", "A", "C", "T2"], meter=6, beat_unit=3, reverb="hall", human=.012, tilt=-1, echo=(1.5, .3, .15, ("celesta", "musicbox")))

# --- Interiors ------------------------------------------------------------------------------------------------------------------
_sho = {"guitar": comp("x:1.5 x:1.5 x | r:.5 x x:1.5 x", 1, 52, 69, 4, .5, .006, .7), "bass": bass("R:1.5 5:.5 R:1.5 5:.5 | R:1.5 5:.5 R:1.5 a:.5"),
        "rim": drum("x..x..x...x..x.. | ..x..x..x..x..x.", .3), "shaker": drum("x-o-x-o-x-o-x-o-", .4), "kick": drum("x..ox..ox..ox..o", .28)}
_sho_ch = "1maj9 | 1maj9 | 29 | 29 | 2m9 | 57s 57b9 | 1maj9 | 5m7 17"
_sho_a = ("5:1.5 3:.5 r:.5 5:.5 7 | 6:.5 5:1.5 r:2 | #4:1.5 2:.5 r:.5 #4:.5 6 | 3':.5 2':1.5 r:2 | 1':1.5 6:.5 r:.5 4:.5 6 | 5:.5 1':1.5 b6:.5 7:1.5 | "
          "3:1.5 5:.5 2:2 | r:.5 4:.5 5 b7 5")
_sho_b = ("6:1.5 1':.5 3':1.5 1':.5 | 2':1.5 1':.5 b7:2 | 5:1.5 7:.5 2':1.5 7:.5 | b7:1.5 5:.5 #1':2 | 1':1.5 6:.5 4:1.5 6:.5 | 5:1.5 7:.5 4:2 | "
          "3:.5 5:.5 7 5:2 | r:.5 5:.5 1' 2' r")
_sho_bch = "4maj7 | b79 | 3m7 | 67b9 | 2m9 | 57 | 1maj9 | 57s"
add("shop", "C", 118, {
    "A": sec(_sho_ch, {**_sho, "vibes": mel(_sho_a, .68)}),
    "A2": sec(_sho_ch, {**_sho, "flute": mel(_sho_a, .66), "epiano": pad(55, 71, 3, .36)}),
    "B": sec(_sho_bch, {**_sho, "clarinet": mel(_sho_b, .68), "epiano": pad(55, 71, 3, .38)}),
}, ["A", "A2", "B", "A2"], reverb="room", swing=.1, lufs=-19)

_mus = {"pizz": comp("r x x", 1, 55, 70, 3, .5, .004), "bass": bass("R:3 | 5:3", vel=.62, hold=.5), "celesta": arp("0:1.5 2:.5 1 | r:3", 1, 70, 87, 3, .3)}
_mus_ch = "1m | 1m | 57b9 | 57b9 | 57 | 57 | 1m | 1m | 17 | 17 | 4m7 | 4m7 | 1m/5 | 57 | 1m | 57"
_mus_a = ("5:.5 b6:.5 5 b3 | 1 r 5, | 4:.5 5:.5 4 2 | 7, r 5, | 2:.5 b3:.5 4 5 | b6 4 7, | 1:.5 2:.5 b3 5 | 1':2 r | b7:1.5 5:.5 3 | 5 b7 1' | "
          "b6:1.5 5:.5 4 | b6 1' b3' | b3' 1' 5 | 4 2 7, | 1:2 r | r 5,:.5 7,:.5 2")
add("museum", "G", 126, {
    "A": sec(_mus_ch, {**_mus, "clarinet": mel(_mus_a, .68)}),
    "T": sec(THEME3_CH, {**_mus, "felt": mel(THEME3, .62), "strings": pad(55, 73, 3, .42)}, key="Bb"),
    "A2": sec(_mus_ch, {**_mus, "clarinet": mel(_mus_a, .68), "flute": mel("r:3 | r b3' 1' | 2':3 | r:3 | r:3 | r 4' 2' | b3':3 | r:3 | r:3 | r 3' 1' | "
              "1':3 | r:3 | r:3 | r 2' 7 | 5:2 r | r:3", .42)}),
}, ["A", "T", "A2"], meter=3, beat_unit=3, reverb="hall", lufs=-20)

_hom_ch = "1maj9 | 6m7 | 4maj7 | 57s 57 | 1maj9/3 | 4maj9 | 2m9 57s | 169"
_hom_a = "3':1.5 2':.5 5:2 | 1':1.5 7:.5 3:2 | 6:1.5 5:.5 6 1' | 1':2 7:2 | 3':1.5 5':.5 2':2 | 1':1.5 7:.5 6 5 | 4 6:.5 1':.5 2':2 | 1':3 r"
_hom = {"guitar": arp("0 1 2 3 2 1 2 1", .5, 50, 68, 4, .42, 2), "bass": bass("R:3 5", vel=.52, hold=1)}
add("home", "F", 66, {
    "A": sec(_hom_ch, {**_hom, "felt": mel(_hom_a, .58)}),
    "T": sec(THEME_CH, {"felt": [mel(THEME_SOFT, .58), arp("r 0 1 2", 1, 50, 65, 3, .32, 2)], "pad": pad(50, 68, 3, .45), "bass": bass("R:4", vel=.5, hold=1)}),
    "A2": sec(_hom_ch, {**_hom, "felt": mel(_hom_a, .56, harm=[-2]), "pad": pad(50, 68, 3, .42),
                       "celesta": mel("r:4 | r:4 | r:4 | r:2 2':.5 5':.5 r | r:4 | r:4 | r:4 | r 5:.5 1':.5 3':2", .36)}),
}, ["A", "T", "A2"], human=.012, reverb="room", lufs=-20, tilt=-1)

add("cave", "A", 58, {
    "A": sec("1m9 | 1m9 | b6maj7 | b6maj7 | 4m9 | 4m9 | 1m/5 | 57s", {
        "kalimba": mel("r 1' b3':.5 2':1.5 | r:3 5 | b3':2 r:2 | r 1' 5:2 | r 4 b6 1' | 5':3 r | r 5 1' b3' | 2':3 r", .5, 1), "pad": pad(48, 65, 3, .55),
        "bass": bass("R:4", hold=1, vel=.5)}),
    "T": sec("1maj9 | 4maj7 | 6m9 | 3m7 | 2m9 | 57s | 6m9 | 6m9", {
        "glass": mel("3 5:.5 6:2.5 | 1':1.5 5:.5 6:2 | 3 5:.5 6:2.5 | 7:1.5 5:.5 3:2 | 4 6:.5 1':2.5 | 2':1.5 1':.5 5:2 | 3:4 | r:4", .62),
        "pad": pad(48, 65, 3, .5), "kalimba": arp("r:2 3 2 | r:4", 1, 67, 84, 4, .36, 2), "bass": bass("R:4", hold=1, vel=.5)}, key="C"),
}, ["A", "T"], reverb="cave", human=.016, lufs=-21, tilt=-2, gains={"pad": .6, "bass": .7}, echo=(.75, .45, .45, ("kalimba",)))

_hal_bch = "4 | 1/3 | 2m7 | 1 | 4 | 1/3 | 27/#4 | 5s4 5"
_hal_b = "1':1.5 7:.5 6 4 | 5:3 r | 4:1.5 5:.5 6 4 | 3:3 r | 1':1.5 7:.5 6 1' | 5:2 1':2 | 2':1.5 1':.5 6 #4 | 1':2 7:2"
_hal_tenor = "5:2 3:2 | 4:4 | 5:2 3:2 | 2:3 3 | 4:2 6:2 | 5:2 4:2 | 4:2 2:2 | 5:4"
_hal_ch = "1 | 4 | 6m | 3m | 2m7 | 57s 57 | 4 5 | 1"
add("hall", "C", 84, {
    "T": sec(_hal_ch, {"reed": [pad(50, 67, 4, .5), mel(THEME, .7)], "bass": bass("R:2 5:2", vel=.62)}),
    "T2": sec(_hal_ch, {"reed": pad(50, 67, 4, .48), "oohs": [mel(THEME, .8), mel(_hal_tenor, .6, -1)], "bass": bass("R:2 5:2", vel=.62),
              "guitar": arp("0 1 2 3 2 1 3 2", .5, 52, 69, 4, .4)}),
    "B": sec(_hal_bch, {"reed": pad(50, 67, 4, .48), "oohs": mel(_hal_b, .8, harm=[-2]), "bass": bass("R:2 5:2", vel=.62),
                        "guitar": comp("x:2 x:2", 1, 52, 69, 4, .4, .02)}),
}, ["T", "B", "T2"], reverb="hall", lufs=-19, gains={"oohs": 1.3, "bass": .85})

_spa = {"pad": pad(50, 68, 3, .55), "bass": bass("R:4", hold=1, vel=.5)}
add("spa", "E", 60, {
    "A": sec("1add9 | 6m7 | 4maj9 | 57s | 1add9 | 3m7 | 4maj9 | 57s", {**_spa, "guitar": mel(
        "5 6:.5 1':2.5 | 3':1.5 2':.5 1':2 | 6 5:.5 3:2.5 | 5:3 r | 5 6:.5 1':2.5 | 5':2 2':2 | 3':1.5 1':.5 6:2 | 1':4", .55), "bell_tone": mel(
        "r:4 | r:3 5' | r:4 | r 2':3 | r:4 | r:4 | r:4 | r 2' 5':2", .38)}),
    "T": sec("1add9 | 4maj7 | 6m9 | 3m7 | 2m9 | 57s | 4maj7 59s | 1add9", {**_spa, "lowflute": mel(THEME_SOFT, .5),
              "guitar": arp("0 1 2 3 r:2", .5, 52, 69, 4, .4, 3), "bell_tone": mel("r:4 | r:3 3' | r:4 | r:4 | r:4 | r:3 2' | r:4 | r 5 1' 3'", .32)}),
    "C": sec("4maj9 | 3m7 | 4maj9 | 57s", {**_spa, "glass": mel("5':2 3':2 | 2':4 | 1':2 3':2 | 2':4", .5), "guitar": arp("0 1 2 3 2 1 r:1", .5, 52, 69, 4, .36, 3)}),
}, ["A", "T", "C"], reverb="hall", human=.014, lufs=-20, tilt=-1.5)

# --- The Sunken Garden: glass and slow bells; one shore asks, the other answers --------------------------------------------------------
_gar = {"pad": pad(50, 69, 3, .5), "kalimba": arp("0 1 2 3 r 3 r 2 | 0 2 1 3 r 2 r r", .5, 58, 77, 4, .38, 2.5), "bass": bass("R:3 5", hold=1, vel=.55)}
_gar_ch = "1maj9 | 2/1 | 1maj9 | 3m7 | 6m9 | 2/#4 | 4maj9 | 57s"
_gar_a = ("5:1.5 7:.5 3':2 | 2':1.5 #4':.5 6:2 | 5:1.5 7:.5 5':2 | 3':3 r | 1':1.5 7:.5 5 3 | #4:1.5 6:.5 2':2 | 3':1.5 1':.5 6:2 | 5:3 r")
_gar_bch = "4maj9 | 4maj9 | 3m7 | 3m7 | 2m9 | 2m9 | 57s | 57s"
_gar_call = "6 1':3 | r:4 | 5 7:3 | r:4 | 4 6:3 | r:4 | 5 2':3 | r:4"
_gar_answer = "r:4 | 3' 1':3 | r:4 | 2' 7:3 | r:4 | 1' 6:3 | r:4 | 5' 2':3"
add("garden", "Gb", 74, {
    "A": sec(_gar_ch, {**_gar, "vibes": mel(_gar_a, .62)}),
    "B": sec(_gar_bch, {"pad": pad(50, 69, 3, .55), "bell_tone": mel(_gar_call, .5), "vibes": mel(_gar_answer, .42), "bass": bass("R:4", hold=1, vel=.55),
                        "guitar": arp("0 1 2 3 2 1 r:1", .5, 50, 69, 4, .4, 3), "chimes": drum("x... | .... | .... | ....", .35)}),
    "T": sec(THEME_CH, {**_gar, "lowflute": mel(THEME_SOFT, .6), "oohs": mel(THEME_TENOR, .42, -1), "bell_tone": mel(
        "r:4 | r:3 5' | r:4 | r:3 2' | r:4 | r:4 | r:4 | r 5 1':2", .34)}),
    "A2": sec(_gar_ch, {**_gar, "vibes": mel(_gar_a, .6, harm=[-2]), "lowflute": mel("r:4 | r:2 6 #4 | r:4 | r:2 5 7 | r:4 | r:2 6 #4 | r:4 | r 5 6 7", .42)}),
}, ["A", "B", "T", "A2"], reverb="hall", human=.012, tilt=-1.5)

add("garden_night", "Gb", 58, {
    "B": sec(_gar_bch, {"pad": pad(49, 67, 3, .5), "bell_tone": mel(_gar_call, .48), "glass": mel(_gar_answer, .42), "bass": bass("R:4", hold=1, vel=.5),
                        "felt": arp("0 1 2 3 r:2", .5, 49, 67, 4, .36, 3)}),
    "T": sec(THEME_CH, {"pad": pad(49, 67, 3, .5), "felt": mel(THEME_SOFT, .52), "bass": bass("R:4", hold=1, vel=.5), "oohs": pad(52, 68, 3, .34),
                        "bell_tone": mel("r:4 | r:3 3' | r:4 | r:4 | r:4 | r:3 2' | r:4 | r 5 1':2", .3)}),
    "A": sec(_gar_ch, {"pad": pad(49, 67, 3, .5), "musicbox": mel(_gar_a, .42), "bass": bass("R:4", hold=1, vel=.5), "guitar": arp("0 2 1 3 r:2", .5, 49, 68, 4, .36, 3)}),
}, ["B", "T", "A"], reverb="hall", human=.014, tilt=-2.5)

# --- The ranch: something shaggy walking in no hurry -----------------------------------------------------------------------------------
_ran = {"ukulele": comp("r x r x:.5 o:.5", 1, 60, 76, 4, .46, .012, .5), "bass": bass("R 5 R 5 | R 5 8 a", vel=.68), "block": drum("x..x..x. | x..x.x..", .34),
        "shaker": drum("x-o-x-o-", .4), "drum_lo": drum("x.......", .4)}
_ran_ch = "1 | 6m7 | 1/3 | 57 | 4 | 1/5 | 2m7 57 | 1"
_ran_a = ("3 5 5:.5 6:.5 5 | 3 1 3 r | 3 5 5:.5 6:.5 1' | 2':2 5 r | 1' 1':.5 7:.5 6 4 | 5:.5 6:.5 5:.5 3:.5 1:2 | 2 4 5:.5 4:.5 2 | 1:2 r:2")
_ran_bch = "4maj7 | 1/3 | 2m7 | 6m7 | 4maj7 | 27/#4 | 57s | 57"
_ran_b = "6 1':.5 6:.5 5 6 | 5 3:3 | 4 6:.5 4:.5 1 4 | 3:3 r | 6 1':.5 6:.5 3':2 | 2':1.5 1':.5 #4 6 | 5:4 | r 5 6 7"
add("ranch", "C", 108, {
    "A": sec(_ran_ch, {**_ran, "clarinet": mel(_ran_a, .78)}),
    "A2": sec(_ran_ch, {**_ran, "clarinet": mel(_ran_a, .74, harm=[-2]), "pizz": arp("0 1 2 1 3 1 2 1", .5, 55, 72, 4, .36, .5)}),
    "B": sec(_ran_bch, {**_ran, "whistle": mel(_ran_b, .74, 1), "guitar": arp("0 1 2 3 1 2 3 2", .5, 52, 71, 4, .42), "strings": pad(55, 72, 3, .36)}),
    "T": sec(THEME_CH, {**_ran, "ocarina": mel(THEME, .76, 1), "clarinet": mel(THEME_TENOR, .5, 0), "marimba": arp("r 0 r 1 r 2 r 1", .5, 57, 74, 3, .36)}),
}, ["A", "A2", "B", "T"], swing=.55, reverb="room")

add("ranch_night", "C", 68, {
    "A": sec(_ran_ch, {"lowflute": mel(_ran_a, .54, 0), "guitar": arp("0 1 2 3 2:2 r:2", .5, 50, 69, 4, .42, 2.5), "pad": pad(50, 68, 3, .45),
                       "bass": bass("R:4", hold=1, vel=.52)}),
    "T": sec(THEME_CH, {"felt": mel(THEME_SOFT, .55), "guitar": arp("0 2 1 3 r:2", .5, 50, 69, 4, .4, 3), "pad": pad(50, 68, 3, .48), "bass": bass("R:3 5", hold=1, vel=.52),
                        "musicbox": mel("r:4 | r:3 5':.5 3':.5 | r:4 | r:3 2':.5 7:.5 | r:4 | r:4 | r:4 | r 5:.5 1':.5 3':2", .34)}),
    "B": sec(_ran_bch, {"clarinet": mel("6 1':3 | 5 3:3 | 4 6:3 | 3:4 | 6 1' 3':2 | 2':2 #4 6 | 5:4 | r:4", .5), "guitar": arp("0 1 2 3 2:2 r:2", .5, 50, 69, 4, .4, 2.5),
                        "pad": pad(50, 68, 3, .48), "bass": bass("R:4", hold=1, vel=.52)}),
}, ["A", "B", "T"], human=.012, tilt=-2, swing=.4)

# --- Title and festival --------------------------------------------------------------------------------------------------------------
_tit = {"guitar": arp("0 1 2 3 2 1 3 2", .5, 52, 71, 4, .5), "bass": bass("R:1.5 5:.5 R 5 | R:1.5 5:.5 8 a"), "brush": drum("..x...x.", .42),
        "shaker": drum("x-o-x-o-", .42), "kick": drum("x.....o.", .4), "strings": pad(55, 74, 4, .5)}
add("title", "D", 86, {
    "I": sec("1maj9 | 4maj9 | 1maj9/3 | 57s", {"guitar": arp("0 1 2 3 2 1 3 2", .5, 52, 71, 4, .45), "strings": pad(55, 74, 3, .4),
             "celesta": mel("r:2 5 2' | 3':3 r | r:2 5 2' | 5':3 r", .45), "bass": bass("R:4", hold=1, vel=.6), "chimes": drum("x... | .... | .... | ....", .6)}),
    "T": sec(THEME_CH, {**_tit, "ocarina": mel(THEME, .78)}),
    "B": sec(_vil_bch, {**_tit, "flute": mel(_vil_b, .74), "marimba": arp("r 0 r 1 r 2 r 1", .5, 57, 74, 3, .38)}),
    "T2": sec(THEME_CH, {**_tit, "ocarina": mel(THEME, .78, harm=[-2]), "oohs": [mel(THEME, .5), mel(THEME_TENOR, .55, -1)],
              "marimba": arp("0 2 1 3 2 1 3 2", .5, 57, 76, 4, .36), "celesta": mel(
              "r:4 | r:3 5':.5 3':.5 | r:4 | r:3 2':.5 7:.5 | r:4 | r:3 2':.5 5':.5 | r:4 | r 5:.5 1':.5 3' 5'", .42)}),
}, ["I", "T", "B", "T2"], swing=.25)

_fes_a = ("1':.5 5:.5 3:.5 5:.5 1' 3' | 2':.5 1':.5 6:.5 1':.5 5:2 | 6:.5 1':.5 6:.5 4:.5 6 1' | 5:.5 3:.5 1:.5 3:.5 5:2 | "
          "6:.5 7:.5 1' 6 3 | 4:.5 5:.5 6 4 1' | 7:.5 6:.5 5 7 2' | 1' 5 1' r")
_fes_ch = "1 | 1 | 4 | 1/3 | 6m7 | 2m7 | 57 | 1"
_fes = {"ukulele": comp("r x r x", 1, 60, 76, 4, .55, .01, .5), "bass": bass("R 5 R 5 | R 5 R a"), "kick": drum("x.x.x.x.", .5),
        "clap": drum("..x...x. | ..x...xx", .5), "tamb": drum("x-x-x-x-", .6), "shaker": drum("x-ox-ox-", .4)}
add("festival", "A", 132, {
    "A": sec(_fes_ch, {**_fes, "reed": mel(_fes_a, .78, 1)}),
    "A2": sec(_fes_ch, {**_fes, "reed": mel(_fes_a, .78, 1, harm=[-2]), "marimba": arp("0 1 2 3 2 1 2 1", .5, 57, 76, 4, .42)}),
    "B": sec("4 | 5 | 3m7 | 6m | 4 | 5 | 1/3 | 17", {**_fes, "flute": mel(
        "1' 6:.5 1':.5 4':1.5 1':.5 | 2':.5 7:.5 5 7:2 | 7:.5 1':.5 2' 7 5 | 1':.5 7:.5 6 3:2 | 6:.5 1':.5 4' 3' 1' | 2':.5 1':.5 7 2':2 | "
        "3':.5 2':.5 1' 5 3 | 5:.5 6:.5 b7 1' 3'", .74, 1), "strings": pad(57, 74, 3, .42)}),
    "T": sec("1 | 4 | 6m7 | 3m7 | 2m7 | 57s 57 | 4 5 | 1", {**_fes, "flute": mel(THEME, .76, 1), "reed": mel(THEME, .6, 1, harm=[-2]),
             "marimba": arp("0 1 2 3 2 1 2 1", .5, 57, 76, 4, .44), "strings": pad(57, 74, 3, .42)}),
}, ["A", "A2", "B", "T", "A2"], reverb="room", swing=.25)

# --- The Muddle: the bay theme on tiptoe, plucked, over a board that creaks ----------------------------------------------------------
_mud = {"bass": bass("R r 5 r | R r 8 a", hold=.45, vel=.7), "pizz": comp("r x r x:.5 o:.5", 1, 55, 72, 3, .38, .006, .4),
        "block": drum("..x...x. | ..x..xx.", .3), "shaker": drum("o.-.o.-.", .38), "creak": drum("x....... | ........ | ....o... | ........", .5), "drum_lo": drum("x.......", .36)}
_mud_bch = "6m7 | 37 | 6m7 | 27 | 4maj7 | 1/3 | 27/#4 | 57s 57"
_mud_b = "6 r:.5 6:.5 1' r | 7 r:.5 #5:.5 3:2 | 6 r:.5 6:.5 3' r | 2' r:.5 1':.5 6:2 | 1':.5 7:.5 6 r 4 | 5:.5 3:.5 5 r 1' | 2':.5 1':.5 6 r #4 | 5:2 4:.5 2:.5 r"
add("muddle", "G", 112, {
    "A": sec(THEME_CH, {**_mud, "pizz": [mel(THEME, .8), _mud["pizz"]]}),
    "B": sec(_mud_bch, {**_mud, "clarinet": mel(_mud_b, .7), "marimba": arp("0 r 2 r 1 r 3 r", .5, 55, 72, 4, .36, .6)}),
    "A2": sec(THEME_CH, {**_mud, "pizz": [mel(THEME_TURN, .78), _mud["pizz"]], "clarinet": mel(THEME_TENOR, .5, -1),
                         "celesta": mel("r:4 | r:3 5':.5 3':.5 | r:4 | r:3 2':.5 7:.5 | r:4 | r:3 2':.5 5':.5 | r:4 | r:4", .36)}),
    "C": sec("2m9 | 57 | 3m7 | 6m7 | 2m9 | 57 | 1maj9 | 57s", {
        "felt": mel("4:.5 6:.5 1' r 6 | 5:3 r | 5:.5 7:.5 2' r 7 | 6:3 r | 4:.5 6:.5 1' r 3' | 2':2 7 r | 5:.5 3:.5 5 7:2 | 5:2 r:2", .6), "bass": bass("R:4", hold=.9, vel=.55),
        "creak": drum("....o... | ........", .46), "block": drum("x....... | ....x.x.", .28), "pad": pad(52, 69, 3, .34)}),
}, ["A", "B", "A2", "C"], swing=.5, reverb="room", lufs=-19)

_mbo_ch = "1m | 1m7 | b6maj7 | b6maj7 | 4m7 | 4m7 | 57s | 57"
_mbo_a = ("b3 5:.5 5:1.5 2' | 1':1.5 5:.5 b3:2 | b3 5:.5 b6:1.5 1' | b7:1.5 b6:.5 5:2 | 4 b6:.5 1':1.5 b3' | 2':1.5 1':.5 b6:2 | 5:.75 4:.25 b3 2 5 | 5:.5 7:.5 2' 4' r")
_mbo = {"bass": bass("R:.5 R:.5 r 5:.5 R:.5 r | R:.5 R:.5 r 8:.5 5:.5 a", hold=.6, vel=.8), "kick": drum("x...x...", .55), "drum_lo": drum("x..x..x. | x..x.xx.", .55),
        "drum_hi": drum("..x...x. | ..x..x.x", .42), "tamb": drum("-.x.-.x.", .42), "creak": drum("x....... | ........", .5)}
_mbo_bch = "b6maj7 | b7 | b3maj7 | 4m7 | b6maj7 | b7 | 57s | 57"
_mbo_b = "1':1.5 b7:.5 b6 1' | 2':3 r | b7:1.5 5:.5 b3 5 | b6:3 r | 1':1.5 b7:.5 b6 b3' | 4':2 2':2 | 1':1.5 2':.5 1':2 | 7:2 5 r"
add("muddle_boss", "E", 144, {
    "A": sec(_mbo_ch, {**_mbo, "pizz": [mel(_mbo_a, .85), arp("0 1 2 1 3 1 2 1", .5, 55, 72, 4, .4, .4)], "clarinet": mel(_mbo_a, .6, -1)}),
    "B": sec(_mbo_bch, {**_mbo, "reed": mel(_mbo_b, .76), "strings": pad(52, 71, 3, .5), "pizz": arp("0 1 2 1 3 1 2 1", .5, 55, 72, 4, .4, .4)}),
    "A2": sec(_mbo_ch, {**_mbo, "reed": mel(_mbo_a, .72), "clarinet": mel(_mbo_a, .55, -1), "pizz": arp("0 1 2 3 2 1 2 1", .5, 55, 74, 4, .46, .4), "strings": pad(52, 71, 3, .44)}),
    "C": sec("4m7 | 4m7 | 1m | 1m | b6maj7 | 4m7 | 57s | 57", {          # it has to get its breath back too
        "pizz": mel("b6:.5 r:.5 1' r:2 | b6:.5 r:.5 1' b3' r | 5:.5 r:.5 b3 r:2 | 5:.5 r:.5 1' b3' r | 1':.5 r:.5 b6 r 1' | b6 r 4 r | 5 r 4 r | 5:.5 5:.5 7 2' 4'", .8),
        "bass": bass("R r:3", hold=.6, vel=.72), "drum_lo": drum("x....... | x.....xx", .5), "creak": drum("....x... | ........", .55), "block": drum("..x...x.", .34)}),
}, ["A", "B", "A2", "C"], reverb="room", lufs=-18.5)

# The door is kept, the lamp is lit: the same tune sitting down
add("cloakroom", "G", 76, {
    "A": sec(THEME_CH, {"felt": mel(THEME_SOFT, .56), "guitar": arp("0 1 2 3 2:2 r:2", .5, 50, 69, 4, .4, 2.5), "bass": bass("R:3 5", hold=1, vel=.5), "creak": drum("........ | ........ | ....o... | ........", .34)}),
    "B": sec(_mud_bch, {"clarinet": mel("6:3 1' | 7:2 #5:2 | 6:3 3' | 2':2 6:2 | 1':1.5 7:.5 6:2 | 5:3 r | 2':1.5 1':.5 6:2 | 5:2 4 2", .48), "pad": pad(50, 68, 3, .42),
                        "guitar": arp("0 2 1 3 r:2", .5, 50, 69, 4, .38, 2.5), "bass": bass("R:4", hold=1, vel=.5)}),
}, ["A", "B"], human=.012, reverb="room", lufs=-21, tilt=-1)

# --- The Understory: the founders' lullaby, got up and gone for a walk ------------------------------------------------------------------
UNDER_CH = "1 | 6m7 | 4maj7 | 3m7 | 2m7 | 1/3 | 57s | 57 | 1 | 6m7 | 4maj7 | 2m7 | 4 57 | 1/5 | 57s 57 | 1"
UNDER = ("3:1.5 3:.5 5 5 | 1':2.5 1':.5 7 | 6:2.5 6:.5 5 | 3:3 r | 4:2.5 4:.5 6 | 5:2.5 5:.5 3 | 2:2.5 2:.5 3 | 2:3 r | "
         "3:1.5 3:.5 5 5 | 1':2.5 1':.5 2' | 3':2.5 3':.5 1' | 6:3 r | 4 5:.5 6:1.5 1' | 5:2.5 5:.5 3 | 2:1.5 3:.5 7, 2 | 1:3 r")
UNDER_LOW = ("1:2 3:2 | 3:4 | 1:2 1:2 | 5,:4 | 2:4 | 3:2 1:2 | 1:4 | 7,:4 | 1:2 3:2 | 3:4 | 6:2 3:2 | 4:4 | 1:2 2:2 | 3:4 | 5,:4 | 1:4")
_und = {"kalimba": arp("0 2 1 3 r 2 1 3 | 0 2 3 1 r 3 2 1", .5, 57, 76, 4, .44, 2), "bass": bass("R 5 R 5 | R 5 8 a", vel=.64, hold=.8), "drum_lo": drum("x...x... | x...x.o.", .5),
        "drum_hi": drum("..x...xo | ..x..ox.", .36), "shaker": drum("-.o.-.o.", .34)}
_und_bch = "6m9 | 6m9 | 4maj9 | 4maj9 | 2m9 | 2m9 | 57s | 57"
_und_b = "r 3' 2' 7 | 1':3 r | r 1' 7 5 | 6:3 r | r 6 1' 3' | 2':1.5 1':.5 6:2 | 5 6 1' 2' | 7:3 r"
add("understory", "D", 104, {
    "A": sec(UNDER_CH, {**_und, "flute": mel(UNDER, .76)}),
    "B": sec(_und_bch, {**_und, "ocarina": mel(_und_b, .66), "strings": pad(54, 73, 3, .4), "marimba": arp("r 2 r 1 r 3 r 2", .5, 55, 72, 4, .34, 1)}),
    "A2": sec(UNDER_CH, {**_und, "flute": mel(UNDER, .76, harm=[-2]), "lowflute": mel(UNDER_LOW, .46), "guitar": arp("0 1 2 3 2 1 3 2", .5, 50, 69, 4, .36)}),
    "T": sec(THEME_CH, {**_und, "ocarina": mel(THEME, .7), "strings": pad(54, 73, 3, .4)}),
}, ["A", "B", "A2", "T"], swing=.2, reverb="hall")

_ubo_ch = "1m | b6maj7 | 4m7 | 5m7 | 4m7 | 1m/b3 | 57s | 57 | 1m | b6maj7 | b3 | 4m7 | 4m7 b7 | 1m/5 | 57s 57 | 1m"
_ubo_a = UNDER.replace("3'", "b3'").replace("3:", "b3:").replace("3 |", "b3 |").replace("7:", "b7:").replace(" 7 |", " b7 |").replace("6", "b6").replace("7, 2", "7, 2")
_ubo = {"bass": bass("R:.5 R:.5 5 R:.5 R:.5 5 | R:.5 R:.5 5 8 a", vel=.8, hold=.6), "drum_lo": drum("x.ox.ox. | x.ox.xxo", .58), "drum_mid": drum("..x...x. | ..x..x..", .42), "kick": drum("x...x...", .5),
        "tamb": drum("-.x.-.x. | -.x.-.xx", .46), "marimba": arp("0 1 2 1 3 1 2 1", .5, 54, 73, 4, .42, .7)}
add("understory_boss", "D", 146, {
    "A": sec(_ubo_ch, {**_ubo, "flute": mel(_ubo_a, .8), "strings": pad(45, 64, 3, .55)}),
    "B": sec(_mbo_bch, {**_ubo, "strings": [mel(_mbo_b, .7, -1), pad(45, 62, 3, .4)], "kalimba": arp("0 2 1 3 2 3 1 2", .5, 60, 79, 4, .46, 1)}),
    "A2": sec(_ubo_ch, {**_ubo, "flute": mel(_ubo_a, .78), "clarinet": mel(_ubo_a, .55, -1), "strings": pad(45, 64, 3, .55)}),
}, ["A", "B", "A2"], reverb="hall", lufs=-18.5)

add("hedge_hall", "D", 84, {
    "A": sec(UNDER_CH, {"lowflute": mel(UNDER, .54), "guitar": arp("0 1 2 3 2:2 r:2", .5, 50, 69, 4, .42, 2.5), "pad": pad(50, 69, 3, .4), "bass": bass("R:3 5", hold=1, vel=.52)}),
    "B": sec(_und_bch, {"kalimba": mel(_und_b, .5), "pad": pad(50, 69, 3, .45), "guitar": arp("0 2 1 3 r:2", .5, 50, 69, 4, .36, 3), "bass": bass("R:4", hold=1, vel=.5)}),
}, ["A", "B"], human=.012, reverb="hall", lufs=-20, tilt=-1)
