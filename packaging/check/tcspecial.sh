# The tcspecial package's checks, which tcs-helpers' make-check.sh puts
# into its installation check, /opt/tcs/libexec/check/tcspecial: see
# check.sh.in there for the functions they call and $files. The Makefile
# puts the minimal example's minimal.ytcs and minimal-sim.yaml into $files
# first.

# The flight executive, without flying anything: its usage, and the device
# types this build holds.
check_tcspecial() {
	check_output tcspecial "--help" "usage: tcspecial" --help
	check_output tcspecial "lists its device types" "serial" --types
}

# The configuration loader: it reads and checks the minimal example's
# configuration as the flight executive would.
check_tcsload() {
	check_output tcsload "verifies a configuration" '"problems":[]' \
		--verify "$files/minimal.ytcs"
	check_refusal tcsload "refuses an unknown option" "--frob" \
		--frob "$files/minimal.ytcs"
}
