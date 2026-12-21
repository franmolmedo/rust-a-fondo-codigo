# Cómo reducir la superficie de una API unsafe

Un puntero y una longitud pueden representar una secuencia válida, pero el compilador no sabe si pertenecen a la misma región de memoria. Una función pública que aceptara ambos datos sin exigir ninguna garantía permitiría combinaciones que nunca debería leer.

El ejercicio C44-E04 expone esta firma:

```rust
pub fn safe_sum(values: &[i32]) -> Option<i32>
```

La función obtiene el puntero y la longitud de la misma vista y delega el trabajo en una operación interna. La vista ya garantiza que los elementos se pueden leer y que están inicializados, alineados y dentro de una región válida durante la llamada. La implementación no guarda ese puntero para usarlo después.

**Separa dos preguntas.** ¿Es válida la lectura? ¿Cabe el resultado en un `i32`? La primera depende del contrato de memoria. La segunda se resuelve con `checked_add`. Prueba una entrada vacía, dos números normales y `[i32::MAX, 1]`. Los resultados esperados son `Some(0)`, la suma representable y `None`.

Para una suma ordinaria basta con iterar sobre la vista en Rust seguro. El valor didáctico de este ejemplo está en identificar qué debe garantizar una frontera con código de bajo nivel.

## Compruébalo en tu equipo

Desde la raíz del [repositorio](../README.es.md), ejecuta esta prueba con Rust instalado.

```sh
cargo test -p course-solutions --locked safe_boundary_constructs_coherent_pointer_and_length
```

[Ver el código](../solutions/src/unsafe_low_level.rs#L78-L93) · [Más prácticas](README.md) · [Rust a fondo en Kindle](https://www.amazon.es/dp/B0HFWLBWW7)
