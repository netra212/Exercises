#[cfg(test)]
mod setup;

macro_rules! metric_route {
    // TODO: match GET $path => $handler and print a registration message
    (GET $path:expr => $handler:expr) => {
        // your println! here
    };
    // TODO: match POST $path => $handler and print a registration message
    (POST $path:expr => $handler:expr) => {
        // your println! here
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

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// metric_route! macro:
//   - Literal tokens like GET and POST can appear directly in macro patterns
//   - Use $path and $handler in the println! body to interpolate them
//   - Look up: macro_rules! literal tokens in patterns
