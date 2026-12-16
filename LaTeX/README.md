
# My LaTeX files!

This folder contains all of the LaTeX I use or have used contained in .sty files.
The core of this is `mycommands.sty`, which holds all of the package imports as
well as commands used basically everywhere else.

You can find an example along with a cheatsheet in examples.pdf

### This is not a fast library! I use a bunch of commands inside a bunch of commands inside a bunch of commands as well as too many libraries!
None of this is optimized in any way except readability for me.

---

All of my .sty files include `mycommands.sty` so it's not strictly necessary to
include it yourself.

`all-semantics.sty` includes imports for all of the various semantics style files.

`semantics.sty` holds the basic semantics commands every other one uses.

`natural-semantics.sty` holds the commands I use for defining natural semantics.

`structural-operational-semantics.sty` holds all the commands I use for defining structural operational semantics.

`hoare-semantics.sty` holds the commands used for hoare logic and hoare semantics as well as how to make annotation trees.


`prooftree.sty` is a library for drawing prooftrees in LaTeX made by Paul Taylor. This library is used to draw all of the necessary trees.


---

Credits: 
- Paul Taylor for creating the fantastic prooftree.sty
- My math professor from whom I stole 60% of these commands even if I've renamed and changed them over time. Name redacted so as to not doxx him.
