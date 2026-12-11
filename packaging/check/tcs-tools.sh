# The tcs-tools package's checks, which tcs-helpers' make-check.sh puts
# into its installation check, /opt/tcs/libexec/check/tcs-tools: see
# check.sh.in there for the functions they call and $files. The Makefile
# puts the minimal example's minimal.ytcs and minimal-sim.yaml into $files
# first.

# The configuration editor, without a window: it prints the minimal
# example's diagram to a PDF.
check_tcs_cfge() {
	check_output tcs-cfge "prints a configuration" "printed" \
		--print "$files/minimal.pdf" "$files/minimal.ytcs" \
		"$files/minimal-sim.yaml"
	check_file tcs-cfge "wrote the PDF" "$files/minimal.pdf"
}

# The verifier: its interface digest, the one the example states, and the
# example with its simulator file, which it finds nothing wrong with.
check_tcs_verify() {
	check_output tcs-verify "gives the interface digest" \
		"$(sed -n 's/^  interface: "\(.*\)"$/\1/p' "$files/minimal.ytcs")" \
		--interface-digest
	check tcs-verify "verifies a configuration" \
		"$files/minimal.ytcs" "$files/minimal-sim.yaml"
}

# The conflict checker: a configuration run twice at once wants the same
# sockets, which it says.
check_tcs_conflict() {
	check_refusal tcs-conflict "finds two runs' conflicts" \
		"both configurations have tcs_cmd.recv" \
		"$files/minimal.ytcs" "$files/minimal.ytcs"
}
