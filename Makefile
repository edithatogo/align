.PHONY: verify verify-deep verify-control verify-a16 verify-plan verify-native assurance-inputs maintenance-check

PYTHON ?= python3
STANDARDS_ROOT ?=
DONOR_ROOT ?=
ALIGN_EVIDENCE_ROOT ?=
export CARGO_TARGET_DIR
ASSURANCE = $(PYTHON) -I -B scripts/verify.py --standards-root "$(STANDARDS_ROOT)" --donor-root "$(DONOR_ROOT)" --output-dir "$(ALIGN_EVIDENCE_ROOT)"

assurance-inputs:
	@test -n "$(STANDARDS_ROOT)" -a -n "$(DONOR_ROOT)" -a -n "$(ALIGN_EVIDENCE_ROOT)" || (echo "Set STANDARDS_ROOT, DONOR_ROOT and a new external ALIGN_EVIDENCE_ROOT; see conductor/assurance.md" >&2; exit 1)

verify: assurance-inputs
	$(ASSURANCE) --lane pr

verify-deep: assurance-inputs
	$(ASSURANCE) --lane deep

verify-control: assurance-inputs
	$(ASSURANCE) --lane control

verify-a16: assurance-inputs
	$(ASSURANCE) --lane deep --require-a16

maintenance-check:
	@git symbolic-ref --short HEAD | grep -vx main
	@test "$$(git -C "$${REPOSITORY_STANDARDS:?}" rev-parse HEAD)" = 06cbb4d763719f0ef00ea22b519c9f496482b8de
	git -C "$$REPOSITORY_STANDARDS" diff --quiet HEAD -- scripts/local_agent_maintenance.py
	git diff --check HEAD
	git diff --quiet HEAD -- Makefile conductor/maintenance-guard.yml
	@test -s conductor/maintenance-guard.yml
	"$${ALIGN_PRIVACY_PYTHON:?}" -IB "$$REPOSITORY_STANDARDS/scripts/local_agent_maintenance.py" check-diff --repo-dir . --config conductor/maintenance-guard.yml
	$(MAKE) verify-plan

verify-plan:
	@test -n "$(STANDARDS_ROOT)" || (echo "Set STANDARDS_ROOT to the reviewed repository-standards source" >&2; exit 1)
	$(PYTHON) -I -B scripts/check_plan.py --standards-root "$(STANDARDS_ROOT)"
	$(PYTHON) -I -B -m unittest discover -s tests -p 'test_plan*.py' -v

verify-native:
	$(PYTHON) -I -B -c 'from pathlib import Path; import sys; p = Path(sys.argv[1]); sys.exit(0 if p.is_absolute() and not p.resolve().is_relative_to(Path.cwd().resolve()) else "CARGO_TARGET_DIR must be absolute and outside the checkout")' "$(CARGO_TARGET_DIR)"
	cargo fmt --all --check
	cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
	cargo test --locked --all-features
	cargo test --locked --no-default-features
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
