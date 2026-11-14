/* Clamps *value into [lo, hi], in place, and reports whether it changed. */
int clamp_in_place(int *value, int lo, int hi) {
    if (*value < lo) { *value = lo; return 1; }
    if (*value > hi) { *value = hi; return 1; }
    return 0;
}
