.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara714 demo

grafico: build
	./bin/ara714 grafico assets/grafico.svg

serve: build
	./bin/ara714 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara714 grafico /tmp/ara714-grafico-check.svg
	diff assets/grafico.svg /tmp/ara714-grafico-check.svg
	./bin/ara714 demo > /dev/null

clean:
	cargo clean
