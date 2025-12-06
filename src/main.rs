use matrix;

fn main() {
    let u = matrix::projection(60., 1., 1., 100.);
    println!("{}", u);
}
