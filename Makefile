.PHONY: check fmt-check clippy test

# Ті самі перевірки, що й у CI
check: fmt-check clippy test

fmt-check:
	cargo fmt --check

clippy:
	cargo clippy --all-targets -- -D warnings

test:
	cargo test
