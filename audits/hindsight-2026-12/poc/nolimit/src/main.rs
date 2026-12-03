//! A stand-in frontend: one process that wants `n` fetches on one route.
use nolimit::{World, boot_now};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (dir, origin, div, who, route, n) = (&a[1], &a[2], a[3].parse::<f64>().unwrap(), &a[4], &a[5], a[6].parse::<usize>().unwrap());
    let w = World::open(std::path::Path::new(dir), origin, div, who);
    for i in 0..n {
        match w.send(route, &format!("/{route}/{who}/{i}")) {
            Ok(s) => println!("{:.3} {who} {route} {i} {} waited {:.2}s lock+admit {:.2}ms", boot_now(), s.status, s.waited, s.lock_overhead * 1e3),
            Err(e) => println!("{:.3} {who} {route} {i} REFUSED {e:?}", boot_now()),
        }
    }
}
