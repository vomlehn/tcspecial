# The tcspecial-test package's checks, which tcs-helpers' make-check.sh
# puts into its installation check, /opt/tcs/libexec/check/tcspecial-test:
# see check.sh.in there for the functions they call and $files. The
# programs that start others, open windows or bind sockets are only asked
# for their usage; the kernel's dummy devices, which need root, are not
# made.

check_tcs_moc() {
	check_output tcs-moc "--help" "usage: tcs-moc" --help
}

check_tcs_relay() {
	check_output tcs-relay "--help" "usage: tcs-relay" --help
	check_refusal tcs-relay "refuses a route it cannot read" \
		"bogus is not a route" bogus
}

check_tcs_sim() {
	check_output tcs-sim "--help" "usage: tcs-sim" --help
}

# The test segsend deletes the segment it is given: that is what it does.
check_segsend() {
	echo segment > "$files/filled.segsend"
	check segsend "takes a filled segment" "$files/filled.segsend"
	if [ -e "$files/filled.segsend" ]; then
		fail segsend "deleted the segment" "it is still there"
	else
		pass segsend "deleted the segment"
	fi
	check_refusal segsend "refuses no segment" "give it one file"
}
