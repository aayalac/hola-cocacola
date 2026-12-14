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

| #  | Tema                                   | Archivo |
|----|----------------------------------------|---------|
| 01 | Variables, shadowing y alcance (scope) | [01_variables_shadowing.rs](examples/01_variables_shadowing.rs) |
| 02 | Referencias (`&`)                      | [02_referencias.rs](examples/02_referencias.rs) |
| 03 | Operadores y expresiones               | [03_operadores_expresiones.rs](examples/03_operadores_expresiones.rs) |
| 04 | Condicionales (`if` como expresión)    | [04_condicionales.rs](examples/04_condicionales.rs) |
| 05 | Préstamo mutable (`&mut`)              | [05_prestamos_mut.rs](examples/05_prestamos_mut.rs) |
| 06 | Préstamos con structs y `Vec`          | [06_prestamos_structs_vec.rs](examples/06_prestamos_structs_vec.rs) |
| 07 | `Option<T>` y `match`                  | [07_option_basico.rs](examples/07_option_basico.rs) |
| 08 | `Option<T>` con structs                | [08_option_con_struct.rs](examples/08_option_con_struct.rs) |
| 09 | `match`                                | [09_expresion_match.rs](examples/09_expresion_match.rs) |
| 10 | `match`                                | [10_match_nulo.rs](examples/10_match_nulo.rs) |
| 11 | `match`                                | [11_match_tupla.rs](examples/11_match_tupla.rs) |
| 12 | `match`                                | [12_match_incrementar.rs](examples/12_match_incrementar.rs) |
| 13 | `loop`                                 | [13_bucles.rs](examples/13_bucles.rs) |
| 14 | `while`                                | [14_while.rs](examples/14_while.rs) |
| 15 | `while`, `let`                         | [15_while_let.rs](examples/15_while_let.rs) |
| 16 | `for`                                  | [16_for.rs](examples/16_for.rs) |
| 17 | `range`, `..`                          | [17_range.rs](examples/17_range.rs) |
| 18 | `while`,                               | [18_ejercicio_while.rs](examples/18_ejercicio_while.rs) |
| 19 | `loop`,                                | [19_ejercicio_loop.rs](examples/19_ejercicio_loop.rs) |
| 20 | `range`,                               | [20_ejercicio_rangos.rs](examples/20_ejercicio_rangos.rs) |
| 21 | `llamado a funciones`,                 | [21_funciones.rs](examples/21_funciones.rs) |
| 22 | `fn`,`for`                             | [22_funciones_rango.rs](examples/22_funciones_rango.rs) |
| 23 | `fn`,`match`, `some`                   | [23_funciones_match.rs](examples/23_funciones_match.rs) |
| 24 | `impl`                                 | [24_implementaciones.rs](examples/24_implementaciones.rs) |
| 25 | `let`                                  | [25_funciones_anonimas.rs](examples/25_funciones_anonimas.rs) |
| 26 | `let`                                  | [26_closures.rs](examples/26_closures.rs) |
| 27 | `let`                                  | [27_closures_2.rs](examples/27_closures_2.rs) |
| 28 | `let`                                  | [28_closures_3.rs](examples/28_closures_3.rs) |
| 29 | `let`                                  | [29_funciones_orden_superior.rs](examples/29_funciones_orden_superior.rs) |



1. Crea `examples/NN_nombre_del_tema.rs` (siguiente número, en snake_case).
2. Escribe un `fn main() { ... }` dentro.
3. Pruébalo con `cargo run --example NN_nombre_del_tema`.
4. Agrega una fila a la tabla de arriba.
