fn main(){
    let precios = vec![100.0, 80.0, 60.2];

    let con_impuestos = procesar_lista(&precios, |x| x * 1.10);
    println!("Con impuestos: {:?}", con_impuestos);

    let con_descuento = procesar_lista(&precios, |x| x - 5.0);
    println!("Con descuento: {:?}", con_descuento);

    // closure que redondea los precios
    fn redondear (x: f64) -> f64{
        x.round()
    }

    let redondeados = procesar_lista(&precios, redondear);
    println!("Redondeados: {:?}", redondeados);
}

fn procesar_lista<F>(datos: &[f64], transformacion: F) -> Vec<f64>
where F: Fn(f64) -> f64,
{
    let mut resultado = Vec::with_capacity(datos.len());
    for &valor in datos.iter(){
        let nuevo = transformacion(valor);
        resultado.push(nuevo);
    }
    resultado
}