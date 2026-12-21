# ¿Por qué Rust rechaza un `push` si todavía queda memoria?

Imagina que quieres leer la primera palabra de un mensaje, añadirle una exclamación y mostrar la palabra original. Este intento produce un error de préstamo.

```rust
let mut text = String::from("hola mundo");
let first = text.split_whitespace().next().unwrap();
text.push('!');
println!("{first}");
```

`first` apunta al interior de `text`. Para ejecutar `push`, la función necesita acceso exclusivo a la cadena. Si el búfer se realojara, la vista podría perder su validez. Incluso si reservas espacio suficiente, la firma de `push` sigue pidiendo ese mismo acceso exclusivo.

**Prueba a cambiar el orden.** Mueve la impresión antes de la modificación. Así termina el último uso de la vista antes de que empiece el préstamo mutable. Si necesitas la palabra después del cambio, decide qué dato necesitas conservar. Para medirla basta con guardar su longitud en bytes. Para conservar una copia independiente puedes usar `to_owned()`.

El ejercicio C05-E03 pone lado a lado dos estrategias. Una usa el último acceso a la referencia y otra delimita la lectura con un bloque. Compara los dos resultados para la entrada `"¡hola!"`. ¿Esperabas el mismo número de bytes que de caracteres?

## Compruébalo en tu equipo

Desde la raíz del [repositorio](../README.es.md), ejecuta esta prueba con Rust instalado.

```sh
cargo test -p course-solutions --locked reading_and_writing_happen_in_separate_phases
```

[Ver el código](../solutions/src/fundamentals.rs#L324-L337) · [Más prácticas](README.md) · [Rust a fondo en Kindle](https://www.amazon.es/dp/B0HFWLBWW7)
