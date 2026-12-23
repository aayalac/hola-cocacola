# hola-cocacola — Fundamentos de Rust

Repositorio de práctica: cada tema es un programa independiente en `examples/`.

## Cómo ejecutar un tema

```bash
cargo run --example 04_condicionales
```

Para compilar todos los temas de una vez:

```bash
cargo build --examples
```

## Temas vistos

| #  | Tema                                                    | Archivo |
|----|---------------------------------------------------------|---------|
| 01 | Variables, shadowing y alcance                         | [01_variables_shadowing.rs](examples/01_variables_shadowing.rs) |
| 02 | Referencias y shadowing (`&`)                          | [02_referencias.rs](examples/02_referencias.rs) |
| 03 | Operadores aritméticos, de comparación y lógicos       | [03_operadores_expresiones.rs](examples/03_operadores_expresiones.rs) |
| 04 | `if` como expresión que devuelve un valor              | [04_condicionales.rs](examples/04_condicionales.rs) |
| 05 | Préstamos mutables con structs (`&mut`)                | [05_prestamos_mut.rs](examples/05_prestamos_mut.rs) |
| 06 | Préstamos inmutables y mutables en structs y `Vec`     | [06_prestamos_structs_vec.rs](examples/06_prestamos_structs_vec.rs) |
| 07 | `Option<T>` y manejo de `Some` y `None` con `match`    | [07_option_basico.rs](examples/07_option_basico.rs) |
| 08 | `Option<T>` aplicado a una estructura                  | [08_option_con_struct.rs](examples/08_option_con_struct.rs) |
| 09 | `match` con variantes de un enum                       | [09_expresion_match.rs](examples/09_expresion_match.rs) |
| 10 | `match` con `Option<T>` y valores nulos                | [10_match_nulo.rs](examples/10_match_nulo.rs) |
| 11 | `match` con tuplas y guardas condicionales             | [11_match_tupla.rs](examples/11_match_tupla.rs) |
| 12 | `match` para transformar un `Option<T>`                | [12_match_incrementar.rs](examples/12_match_incrementar.rs) |
| 13 | Bucle `loop`, `break` y devolución de un valor         | [13_bucles.rs](examples/13_bucles.rs) |
| 14 | Bucle `while` y decremento de una variable             | [14_while.rs](examples/14_while.rs) |
| 15 | `while let` para procesar elementos de un `Vec`        | [15_while_let.rs](examples/15_while_let.rs) |
| 16 | Iteración con `for` sobre referencias                  | [16_for.rs](examples/16_for.rs) |
| 17 | Rangos inclusivos y repetición de iteradores           | [17_range.rs](examples/17_range.rs) |
| 18 | Ejercicio de conteo con `while`                        | [18_ejercicio_while.rs](examples/18_ejercicio_while.rs) |
| 19 | Ejercicio de acumulación y salida con `loop`           | [19_ejercicio_loop.rs](examples/19_ejercicio_loop.rs) |
| 20 | Ejercicio de rangos y clasificación par/impar          | [20_ejercicio_rangos.rs](examples/20_ejercicio_rangos.rs) |
| 21 | Definición y llamada de funciones con valor de retorno | [21_funciones.rs](examples/21_funciones.rs) |
| 22 | Funciones con slices y una estructura `Rango`          | [22_funciones_rango.rs](examples/22_funciones_rango.rs) |
| 23 | Funciones que devuelven `Option<T>` y `match`          | [23_funciones_match.rs](examples/23_funciones_match.rs) |
| 24 | Implementación de métodos y funciones asociadas        | [24_implementaciones.rs](examples/24_implementaciones.rs) |
| 25 | Funciones anónimas y closures con parámetros           | [25_funciones_anonimas.rs](examples/25_funciones_anonimas.rs) |
| 26 | Captura mutable de variables en closures               | [26_closures.rs](examples/26_closures.rs) |
| 27 | Captura por movimiento con `move` en closures          | [27_closures_2.rs](examples/27_closures_2.rs) |
| 28 | Closures como parámetros y función `procesar_lista`    | [28_closures_3.rs](examples/28_closures_3.rs) |
| 29 | Funciones de orden superior y composición de funciones | [29_funciones_orden_superior.rs](examples/29_funciones_orden_superior.rs) |
| 30 | iterar con `ìter()`| [30_iterador.rs](examples/30_iterador.rs) |
| 29 | iterar con `into_ìter()` | [31_iterador_1.rs](examples/31_iterador_2.rs) |



1. Crea `examples/NN_nombre_del_tema.rs` (siguiente número, en snake_case).
2. Escribe un `fn main() { ... }` dentro.
3. Pruébalo con `cargo run --example NN_nombre_del_tema`.
4. Agrega una fila a la tabla de arriba.
