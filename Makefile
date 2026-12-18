.PHONY: verify verify-plan verify-native

PYTHON ?= python3
STANDARDS_ROOT ?=

verify: verify-plan verify-native

verify-plan:
	@test -n "$(STANDARDS_ROOT)" || (echo "Set STANDARDS_ROOT to the reviewed repository-standards checkout" >&2; exit 1)
	$(PYTHON) -I -B scripts/check_plan.py --standards-root "$(STANDARDS_ROOT)"
	$(PYTHON) -I -B -m unittest discover -s tests -p 'test_plan_contract.py' -v

verify-native:
	cargo fmt --all --check
	cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
	cargo test --locked --all-features
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
