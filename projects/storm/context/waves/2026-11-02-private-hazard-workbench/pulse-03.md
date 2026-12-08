# Pulse 03 — packaging count correction before qualification

The first clean package attempt stopped because an overbroad native-test count
replacement also changed the expected example count from four to seven. The
packager now explicitly requires the actual four examples: complete synthetic,
three warnings, unknown weather reference and ignored metadata. Native source
replay still requires seven original tests, eight adapter tests, 115 complete
reports, fourteen refusals and 29 browser cases. No behavioral assertion or
original control changed. Full clean packaging/replay and authenticated artifact
checks must pass at the corrected head before admission or merge.
