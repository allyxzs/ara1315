CARGO := $(shell command -v cargo 2>/dev/null || echo $$HOME/.cargo/bin/cargo)
.PHONY: build test demo serve grafico assets check clean
build:
	$(CARGO) build --release
test:
	$(CARGO) test
demo: build
	./bin/ara1315 demo
serve: build
	./bin/ara1315 serve
grafico: build
	./bin/ara1315 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	$(CARGO) build --release
	./bin/ara1315 grafico /tmp/ara1315-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1315-grafico-check.svg
	./bin/ara1315 demo > /dev/null
	./bin/ara1315 curate exemplo/acervo.json > /dev/null
clean:
	$(CARGO) clean
