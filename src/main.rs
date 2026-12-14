const PRINCIPAL: f64 = 100.0;
const RATE: f64 = 0.03;

fn future_value(principal: f64, rate: f64, years: u32) -> f64 {
    let fv = principal * (1 as f64 + rate).powf(years.into());
    return fv
}

fn when_principal_doubles(rate: f64) -> f64 {
    return (2 as f64).log2() / (1 as f64 + rate).log2()
}

fn compute_log(f: f64) {
    println!("{}", f.log2())
}

fn present_value(cash_flows: &[f64], rate: f64) -> f64 {
    let mut sum_of_pf = 0 as f64;
    for (idx, cf) in cash_flows.iter().enumerate() {
        let idx = idx + 1;
        let b = cf / (1 as f64 + rate).powf(idx as f64);
        sum_of_pf += b;
    }
    sum_of_pf
}

fn calculate_bond_rate(target_value: f64, cash_flows: &[f64]) -> (f64, f64) {
    let mut lo = 0.0;
    let mut hi = 1.0;
    loop {
        let mid = (lo + hi) / 2 as f64;
        let s = present_value(cash_flows, mid);
        if s > target_value {
            lo = mid;
        }
        else if s < target_value {
            hi = mid;
        }
        if (target_value - s).abs() <= 0.0000000001 {
            return (mid, s);
        }
    }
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

    // Using function
    let n_doubles = when_principal_doubles(RATE);
    println!("n_doubles: {}", n_doubles);

    // if rate is 6%
    let new_rate = 0.06;
    let n_doubles = when_principal_doubles(new_rate);
    println!("if rate is 6%, principal doubles in {} years", n_doubles);

    // if rate is 100%
    let new_rate = 1.00;
    let n_new = when_principal_doubles(new_rate);
    println!("if rate is 100%, principal doubles in {} years", n_new);

    // Compute log
    compute_log(1.03);

    // Compute cash flows
    let cash_flows = [5.0, 5.0, 105.0];
    let discount_rate = 0.07;
    let sum_of_pv = present_value(&cash_flows, discount_rate);
    println!("{}", sum_of_pv);

    // Compute bond rage
    let cash_flows = [5.0, 5.0, 105.0];
    let target_pv = 97.0;
    let (bond_rate, computed_value) = calculate_bond_rate(target_pv, &cash_flows);
    println!("Bond rate {} to achieve target_pv of {}, with computed value of {}", bond_rate, target_pv, computed_value);
}
