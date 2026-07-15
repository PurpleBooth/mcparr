.PHONY: test-integration

# Integration tests: mcparr + not-another-openapi-proxy + stub server.
# Delegates to the justfile recipe of the same name. Requires `just` and
# `specdown` to be installed.
test-integration:
	just test-integration
