fn main(){
    let mut contador = 0;
    // closure que incrementa el contador
    let mut incrementar = || {
        contador += 1;        
    };

    incrementar();
    incrementar();

    println!("Contador: {}", contador);
}