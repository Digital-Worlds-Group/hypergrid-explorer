"""HGE LiveMesh for Maya: preview rigged and static mesh edits live in
HyperGrid Explorer, without saving or uploading. Maya 2022 and later (Python 3).

Open the window with:

    import hge_live_maya
    hge_live_maya.show()
"""

VERSION = "0.5.2"


def show():
    from . import ui
    return ui.show()
