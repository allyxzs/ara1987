.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1987 demo
grafico:
	./bin/ara1987 grafico assets/grafico.svg
serve:
	./bin/ara1987 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1987 grafico /tmp/ara1987-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1987-grafico-check.svg
	./bin/ara1987 demo > /dev/null
	./bin/ara1987 archive exemplo/archive.json > /dev/null
clean:
	cargo clean
