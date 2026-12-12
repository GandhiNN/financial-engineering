const PRINCIPAL: f64 = 100.0;
const RATE: f64 = 0.03;

fn future_value(principal: f64, rate: f64, years: u32) -> f64 {
    let fv = principal * (1 as f64 + rate).powf(years.into());
    return fv
}

fn main() {
    // future value calculation
    let years = 10;

    let fv = future_value(PRINCIPAL, RATE, years);
    println!("{}", fv);

    // when principal doubles?
    // loop through number of years to find out when the initial
    // principal will be > 200
    let fv_double = 200 as f64;
    let mut years = 0;
    loop {
        if future_value(PRINCIPAL, RATE, years) > fv_double {
            break
        }
        years += 1;
    }
    println!("principal doubles in {} years", years);
}
