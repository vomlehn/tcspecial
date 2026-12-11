# The tcspecial-examples package's checks, which tcs-helpers'
# make-check.sh puts into its installation check,
# /opt/tcs/libexec/check/tcspecial-examples: see check.sh.in there for the
# functions they call and $files. The ground stations start tcspecial and
# bind sockets, so they are only run far enough to refuse an option.

check_beacon() {
	check_refusal beacon "reads its command line" "usage: beacon" --frob
}

check_lorem_gateway() {
	check_refusal lorem_gateway "reads its command line" \
		"usage: lorem_gateway" --frob
}

# tcsx with no example named lists those installed.
check_tcsx() {
	check_output tcsx "lists the examples" "minimal"
}
