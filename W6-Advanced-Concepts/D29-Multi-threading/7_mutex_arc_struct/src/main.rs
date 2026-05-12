#[cfg(test)]
mod setup;

use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug)]
struct AuditLog {
    latest_entry: String,
    entries_logged: i32,
}

/* ========================================================== */
/*                         🦀 MAIN 🦀                         */
/* ========================================================== */

fn main() {
    println!("📝 Multiple Services Writing to Shared Audit Log!\n");

    // TODO: wrap AuditLog in Arc<Mutex<>> so multiple threads can write to it safely
    let audit_log = Arc::new(Mutex::new(AuditLog {
        latest_entry: "System initialized".to_string(),
        entries_logged: 0,
    }));

    let mut services = vec![];

    for service_id in 1..=5 {
        // TODO: clone the Arc for each thread, then lock the Mutex inside the thread
        let my_audit_log = Arc::clone(&audit_log);

        let service = thread::spawn(move || {
            let mut entry = my_audit_log.lock().unwrap();

            println!("🔧 Service {}: Writing to audit log!", service_id);

            // Write audit entry
            entry.entries_logged += 1;
            entry.latest_entry = format!("Service {} action logged (entry #{})", service_id, entry.entries_logged);

            println!("🔧 Service {}: Log updated: {:?}", service_id, entry);

            // entry is dropped here - audit log lock is released!
        });

        services.push(service);
    }

    // Wait for all services to finish
    for service in services {
        service.join().unwrap();
    }

    // Let's see the final audit log state
    let final_log = audit_log.lock().unwrap();
    println!("\n📊 Final audit log state: {:?}", *final_log);
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// Arc<Mutex<Struct>>:
//   - The pattern is the same as with primitives — Arc for sharing, Mutex for mutation
//   - Access struct fields through the MutexGuard with dot notation
//   - Look up: Arc::clone, Mutex::lock, MutexGuard deref
