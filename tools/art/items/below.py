"""Icons of what comes from the Muddle. Those of the Understory are in a file of their own."""
import weapons
from reg import fin
from px import Px


def build():
    weapons.icons()
    # four holes, and no coat
    p = Px().ell(7.5, 7.5, 6, 6, "red", 1, 3)
    p.ell(7.5, 7.5, 4, 4, "red", flat=1).ell(7.5, 7.8, 3.6, 3.4, "red", flat=2)
    for x in (5, 9):
        for y in (5, 9):
            p.rect(x, y, 2, 2, "red", 0)
    p.line(7, 7, 8, 8, "sand", 3).dots([(7, 8), (8, 7)], "sand", 2)
    fin("lost_button", p)
    p = Px()
    # a thread that has let go at one end
    for y, (a, b) in enumerate(((4, 9), (3, 10), (3, 10), (3, 10), (3, 10), (4, 9)), 5):
        for x in range(a, b + 1):
            p.dot(x, y, "teal", 3 if (x + y) % 3 == 0 and x < 8 else 2 if (x + y) % 3 else 1)
    p.rect(3, 3, 8, 2, "wood", 3).rect(3, 11, 8, 2, "wood", 2).rect(3, 3, 8, 1, "wood", 4)
    fin("loose_thread", p)
    for x, y in ((11, 9), (12, 10), (13, 10), (14, 9), (14, 8), (13, 7), (12, 7), (12, 6), (13, 5), (14, 4)):
        p.dot(x, y, "teal", 2)
