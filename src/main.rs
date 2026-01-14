mod logs;

fn main() {
    for i in 0..5 {
        log_info!("Hi {}", i);
        log_debug!("Hi {}", i);
        log_err!("Hi {}", i);
    }
}
