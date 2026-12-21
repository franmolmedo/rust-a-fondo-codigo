# Tu cliente envía una línea. ¿Cuántas lecturas necesita el servidor?

Un cliente escribe los tres bytes de `ab\n`. El servidor podría recibirlos de una vez o tener que esperar a varias lecturas. TCP conserva el orden de los bytes. La aplicación decide dónde termina cada mensaje.

El servicio de sumas del apéndice F separa la lectura de la trama del cálculo. Su prueba crea un canal asíncrono en memoria con capacidad para un solo byte mediante `tokio::io::duplex(1)`. Una tarea escribe la línea completa mientras la otra la va leyendo. Así se fuerza la fragmentación sin depender de la velocidad de una red.

**Predice el límite.** Con un máximo de tres bytes, el salto de línea también ocupa espacio y `ab\n` cabe exactamente. Compara este caso con el de una petición que alcanza el límite sin terminador. Busca después la prueba que establece un plazo para un cliente inactivo.

El siguiente paso es ejecutar `real_tcp_round_trip_and_overflow`. Esa prueba abre un puerto local asignado por el sistema y comprueba la respuesta completa. Ambas pruebas se complementan. Una controla la fragmentación y la otra verifica la comunicación real.

## Compruébalo en tu equipo

Desde la raíz del [repositorio](../README.es.md), ejecuta esta prueba con Rust instalado.

```sh
cargo test --manifest-path appendices/Cargo.toml -p sum-service --test network --locked frame_reader_handles_short_chunks_and_exact_limits
```

[Ver el código](../appendices/sum-service/tests/network.rs) · [Más prácticas](README.md) · [Rust a fondo en Kindle](https://www.amazon.es/dp/B0HFWLBWW7)
