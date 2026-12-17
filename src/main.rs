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

fn compute_discount_factor(rate: f64, years: u32) {
    let disc_fac =  1.0/(1.0+rate).powf(years as f64);
    println!("discount factor for rate {} at year: {}, is {}", rate, years, disc_fac);
}

fn calculate_bond_rate(target_value: f64, cash_flows: &[f64]) -> Result<(f64, f64), String> {
    let mut lo = -0.99;
    let mut hi = 1.0;
    // Price check at both boundaries
    let price_at_lo = present_value(cash_flows, lo);
    let price_at_hi = present_value(cash_flows, hi);
    // if price_at_lo < target_value then the rate is not found in the bracket
    // or if price at hi > target_value then the rate is not found in the bracket 
    if price_at_lo < target_value || price_at_hi > target_value {
        return Err("There is no rate in the bracket".to_string())
    }
    for _ in 0..200 {
        let mid = (lo + hi) / 2 as f64;
        let s = present_value(cash_flows, mid);
        if s > target_value {
            lo = mid;
        }
        else if s < target_value {
            hi = mid;
        }
        if (target_value - s).abs() <= 0.0000000001 {
            return Ok((mid, s));
        }
    }
    Err("No value is returned".to_string())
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

    // // Compute bond rate
    // let cash_flows = [5.0, 5.0, 105.0];
    // let target_value = 97.0;
    // match calculate_bond_rate(target_value, &cash_flows) {
    //     Ok((rate, value)) => println!("Rate: {} produces value of: {}", rate, value),
    //     Err(error) => println!("Error: {}", error),
    // }

    // Test with impossible target value
    let target_value_too_small = 10.0;
    match calculate_bond_rate(target_value_too_small, &cash_flows) {
        Ok((rate, value)) => println!("Rate: {} produces value of: {}", rate, value),
        Err(error) => println!("Error: {}", error),
    }

    // Compute discount factor at year 3 using different rate
    let years = 3;
    let rate_1 = 0.01;
    let rate_2 = 0.02;
    let rate_3 = 0.03;
    let rate_4 = 0.04;
    let rate_5 = 0.05;
    let rate_6 = 0.06;
    let rate_7 = 0.07;
    let rate_8 = 0.08;
    let rate_9 = 0.99;
    compute_discount_factor(rate_1, years);
    compute_discount_factor(rate_2, years);
    compute_discount_factor(rate_3, years);
    compute_discount_factor(rate_4, years);
    compute_discount_factor(rate_5, years);
    compute_discount_factor(rate_6, years);
    compute_discount_factor(rate_7, years);
    compute_discount_factor(rate_8, years);
    compute_discount_factor(rate_9, years);
}
