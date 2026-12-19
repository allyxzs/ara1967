.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1967 demo
grafico:
	./bin/ara1967 grafico assets/grafico.svg
serve:
	./bin/ara1967 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1967 grafico /tmp/ara1967-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1967-grafico-check.svg
	./bin/ara1967 demo > /dev/null
	./bin/ara1967 sauce exemplo/sauce.json > /dev/null
clean:
	cargo clean
