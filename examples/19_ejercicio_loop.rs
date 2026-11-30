fn main (){
    let mut n = 1;
    let valor_final = loop {
        println!(" n: {}", n);
        n *= 2;
        if n > 32{
            break n;
        }
    };
    println!("El valor final del loop es: {}", valor_final);
}