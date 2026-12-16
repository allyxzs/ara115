# ARA 115 — APIs Explicadas
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara115 demo

serve: build
	./bin/ara115 serve

grafico: build
	./bin/ara115 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara115 grafico /tmp/grafico-115.svg
	diff assets/grafico.svg /tmp/grafico-115.svg
	./bin/ara115 demo > /dev/null
	./bin/ara115 requisitar exemplo/requisicao-exemplo.json > /dev/null

clean:
	cargo clean
