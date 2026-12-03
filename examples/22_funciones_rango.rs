struct Rango{
    min: i32,
    max: i32,
}

fn main(){
    let nums = vec![10,3,5,7,2];
    let rango = min_max_strucs(&nums);
    println!("El número menor de la esrtuctura es: {} y el mayor es: {}", rango.min, rango.max);
}

fn min_max_strucs(valores: &[i32]) -> Rango{
    let mut min = valores[0];
    let mut max = valores[0];

    for &x in valores{
        if x < min{
            min = x;
        }
        if x > max{
            max = x;
        }
    }

    Rango { min, max}
}