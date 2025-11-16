#[cfg(test)]
mod setup;

macro_rules! metric_route {
    // TODO: Implement the GET route handler
    // Research: How to match GET $path => $handler in a macro
    (GET $path:expr => $handler:expr) => {
        // TODO: Add println! statement here
    };
    // TODO: Implement the POST route handler
    // Research: How to match POST $path => $handler in a macro
    (POST $path:expr => $handler:expr) => {
        // TODO: Add println! statement here
    };
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    metric_route!(GET "/metrics/cpu" => "get_cpu");
    metric_route!(POST "/metrics/reset" => "reset_metrics");
    metric_route!(GET "/metrics/memory" => "get_memory");
}
