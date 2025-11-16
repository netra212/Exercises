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

    // TODO: Wrap AuditLog in Arc<Mutex<>> to share it safely across threads
    // Research: Why do we need both Arc and Mutex for shared mutable state?
    let audit_log = Arc::new(Mutex::new(AuditLog {
        latest_entry: "System initialized".to_string(),
        entries_logged: 0,
    }));

    let mut services = vec![];

    // Let 5 services write to the log
    for service_id in 1..=5 {
        // TODO: Clone the Arc to give each thread a reference to the AuditLog
        // Research: What is the difference between Arc::clone() and .clone()?
        let my_audit_log = Arc::clone(&audit_log);

        let service = thread::spawn(move || {
            // TODO: Lock the Mutex to access the AuditLog data
            // Research: What happens if you try to access the data without locking?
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
