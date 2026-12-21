# ¿Quién vuelve a llamar a un Future que devuelve Pending?

Un temporizador acaba de decir que aún no ha vencido. Si el ejecutor lo consulta en un bucle continuo, consume CPU para descubrir siempre lo mismo. Si nunca vuelve a consultarlo, la tarea se queda bloqueada.

El ejemplo `PendingOnce` permite aislar esa decisión. Dibuja dos casillas en papel y empieza con el estado `false`.

| Llamada a poll | Estado al entrar | Acción | Respuesta |
|---|---|---|---|
| Primera | false | Guarda true y avisa al waker | Pending |
| Segunda | true | Entrega el valor | Ready("done") |

El aviso permite al ejecutor volver a programar la tarea. No promete una llamada inmediata ni una llamada por cada aviso. En una operación de entrada y salida, lo normal es registrar el aviso y esperar a que el recurso progrese.

**Haz una predicción.** Si eliminas el aviso en este ejemplo, ¿fallará la prueba? Fíjate en `Waker::noop()`. La prueba llama a `poll` dos veces a mano. Comprueba el cambio de estado y el contador, pero por sí sola no prueba que un ejecutor real vuelva a despertar la tarea. Esa diferencia determina qué prueba añadirías a continuación.

## Compruébalo en tu equipo

Desde la raíz del [repositorio](../README.es.md), ejecuta esta prueba con Rust instalado.

```sh
cargo test -p course-solutions --locked wrapper_counts_each_poll
```

[Ver el código](../solutions/src/memory.rs#L998-L1025) · [Más prácticas](README.md) · [Rust a fondo en Kindle](https://www.amazon.es/dp/B0HFWLBWW7)
