"""Pakuje apworld/south_park_sot do south_park_sot.apworld (ścieżka wyjściowa jako argument)."""
import os, sys, zipfile
src = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'apworld')
with zipfile.ZipFile(sys.argv[1], 'w', zipfile.ZIP_DEFLATED) as z:
    for root, dirs, files in os.walk(os.path.join(src, 'south_park_sot')):
        dirs[:] = [d for d in dirs if d != '__pycache__']
        for f in files:
            p = os.path.join(root, f)
            z.write(p, os.path.relpath(p, src).replace(os.sep, '/'))
print('spakowane', sys.argv[1])
