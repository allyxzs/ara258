# ARA 258 — Torcedores Conectados
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara258 demo

serve: build
	./bin/ara258 serve

grafico: build
	./bin/ara258 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara258 grafico /tmp/ara258-grafico-check.svg
	diff assets/grafico.svg /tmp/ara258-grafico-check.svg
	./bin/ara258 demo > /dev/null
	./bin/ara258 analisar exemplo/torcida.jsonl > /dev/null

clean:
	cargo clean
