export WASI_SYSROOT := "./wasi-sdk/share/wasi-sysroot"
export PATH := ./wasi-sdk/bin:$(PATH)

CURL := curl
WIT_BINDGEN := wit-bindgen

build: plugin.wasm

out:
	mkdir out/

plugin.wasm: interfaces my_plugin.c out
	clang plugin.c plugin_component_type.o my_plugin.c -o out/plugin-core.wasm -mexec-model=reactor --target=wasm32-wasi  --sysroot=${WASI_SYSROOT}
	wasm-tools component new out/plugin-core.wasm -o out/plugin.full.wasm
	wasm-tools strip out/plugin.full.wasm > out/plugin.wasm

plugin.c:
	$(WIT_BINDGEN) c ../../plugin.wit

interfaces: plugin.c

clean:
	rm -rf plugin.c plugin.h plugin_component_type.o out/

clean-all: clean
	rm -rf wasi-sdk

sdk-macos-arm64:
	curl -s -L -O https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-25/wasi-sdk-25.0-arm64-macos.tar.gz
	tar xzf wasi-sdk-25.0-arm64-macos.tar.gz
	rm wasi-sdk-25.0-arm64-macos.tar.gz
	mv wasi-sdk-25.0-arm64-macos wasi-sdk

sdk-windows-x86_64:
	curl -s -L -O https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-25/wasi-sdk-25.0-x86_64-windows.tar.gz
	tar xzf wasi-sdk-25.0-x86_64-windows.tar.gz
	rm wasi-sdk-25.0-x86_64-windows.tar.gz
	mv wasi-sdk-25.0-x86_64-windows wasi-sdk

sdk-linux-x86_64:
	curl -s -L -O https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-25/wasi-sdk-25.0-x86_64-linux.tar.gz
	tar xzf wasi-sdk-25.0-x86_64-linux.tar.gz
	rm wasi-sdk-25.0-x86_64-linux.tar.gz
	mv wasi-sdk-25.0-x86_64-linux wasi-sdk