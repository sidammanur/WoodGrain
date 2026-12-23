# Prototype

The rough experiment behind the brief. Reference only.

- `field.c`: solves for the height field. Mode 0 is plain Laplace, mode 1 adds the slope limit.
- `astar.c`: one-at-a-time 45-degree A* router, used as the baseline.
- `run.py`: runs cases A, B and C, prints lengths and spacing, saves plots.
- `speed.py`: coarse-grid timing, the tightened slope limit and cases that are too tight.

Run it with:

    pip install numpy contourpy shapely matplotlib
    cc -O3 -march=native -ffast-math field.c -o field -lm
    cc -O3 -march=native astar.c -o astar -lm
    python3 run.py

Timings depend on the machine. Lengths should match the brief to within 1%.
