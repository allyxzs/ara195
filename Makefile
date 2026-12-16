# ARA 195 — Eletrônica do Zero
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara195 demo

serve: build
	./bin/ara195 serve

grafico: build
	./bin/ara195 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara195 demo > /dev/null
	./bin/ara195 calcular exemplo/circuito.json > /dev/null
	./bin/ara195 cores vermelho vermelho marrom dourado > /dev/null
	./bin/ara195 grafico /tmp/ara195-grafico-check.svg
	diff assets/grafico.svg /tmp/ara195-grafico-check.svg

clean:
	cargo clean
