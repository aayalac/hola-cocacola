fn main(){
    let nombres = vec!["Ana", "Bob", "Charlie"];

    for nombre in nombres.into_iter() {
        println!("Hola {}", nombre);
    }
}