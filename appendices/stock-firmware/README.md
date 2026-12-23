# Stock firmware

The Cortex-M4 program of Appendix M for the MPS2 AN386 board model. From this
directory:

```console
cargo test --lib --locked
rustup target add thumbv7em-none-eabihf --toolchain 1.95.0
cargo build --release --target thumbv7em-none-eabihf --locked
qemu-system-arm -M mps2-an386 -display none -monitor none -serial stdio -semihosting -kernel target/thumbv7em-none-eabihf/release/stock-firmware
```

The program prints two inventory records on UART0 and exits through
semihosting. It has not been run on physical hardware. On a board without a
debugger the semihosting call stops the processor.

Code: MIT. Author: Francisco M. Olmedo Bueno. Developed with AI assistance.
