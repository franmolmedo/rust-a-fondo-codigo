# ¿Cuándo necesitas Arc y cuándo necesitas Mutex?

Un contador se comparte entre el hilo principal y un trabajador. Empieza en uno. El trabajador lo incrementa y el hilo principal consulta el resultado después de esperar con `join`.

En el ejercicio C31-E02 el tipo completo es `Arc<Mutex<Cell<u32>>>`. Parece una forma exagerada de contar, pero cada capa permite comprobar una propiedad distinta.

- `Arc` mantiene vivo el mismo objeto mientras lo usan sus propietarios.
- `Mutex` concede acceso exclusivo mientras se mantiene la guarda.
- `Cell` admite mutación interior y permite estudiar un tipo que es `Send` sin ser `Sync`.

Quitar el mutex y compartir directamente `Arc<Cell<u32>>` entre hilos dejaría las operaciones sobre la celda sin sincronización. Una cuenta de referencias atómica protege el recuento de propietarios.

**Haz una prueba de diseño.** Para un contador sencillo, compara la versión con un `AtomicU32`. Antes de elegirlo, comprueba el comportamiento en el máximo del tipo. El ejemplo usa suma saturada. Un simple `fetch_add` se desborda de forma circular, por lo que cambiarlo sin más alteraría el contrato.

## Compruébalo en tu equipo

Desde la raíz del [repositorio](../README.es.md), ejecuta esta prueba con Rust instalado.

```sh
cargo test -p course-solutions --locked mutex_requires_send_but_not_sync_from_its_payload
```

[Ver el código](../solutions/src/concurrency.rs#L350-L361) · [Más prácticas](README.md) · [Rust a fondo en Kindle](https://www.amazon.es/dp/B0HFWLBWW7)
