.PHONY: check fmt-check clippy test deny

# Ті самі перевірки, що й у CI, плюс deny (лише локально)
check: fmt-check clippy test

fmt-check:
	cargo fmt --check

clippy:
	cargo clippy --all-targets -- -D warnings

test:
	cargo test

# Вразливості, ліцензії та джерела залежностей (налаштування в deny.toml)
deny:
	@command -v cargo-deny >/dev/null || { echo "Install it first: cargo install cargo-deny --locked"; exit 1; }
	cargo deny check
