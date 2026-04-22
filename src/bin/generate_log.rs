use std::fs::File;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let services = vec![
        "auth-service",
        "payment-service",
        "catalog-service",
        "database-service",
        "notification-service",
        "api-gateway",
        "cache-service",
    ];

    let info_messages = vec![
        "User login success",
        "User logout",
        "Product viewed",
        "Search performed",
        "Email sent",
        "Cache hit",
        "Request processed",
    ];

    let warning_messages = vec![
        "Slow response",
        "Too many attempts",
        "High connection count",
        "Cache miss",
        "Retry attempt",
        "Rate limit approaching",
    ];

    let error_messages = vec![
        "Invalid password",
        "Timeout",
        "Connection lost",
        "Database error",
        "Authentication failed",
        "Payment declined",
    ];

    let mut file = File::create("large_test.log")?;

    println!("Genererer stor logfil...");

    for day in 19..22 {
        for hour in 8..20 {
            for minute in 0..60 {
                let timestamp = format!("2026-04-{:02} {:02}:{:02}:00", day, hour, minute);
                
                let log_type = minute % 10;
                
                let (level, message) = if log_type < 6 {
                    ("INFO", info_messages[minute % info_messages.len()])
                } else if log_type < 9 {
                    ("WARNING", warning_messages[minute % warning_messages.len()])
                } else {
                    ("ERROR", error_messages[minute % error_messages.len()])
                };

                let service = services[minute % services.len()];
                let extra_info = format!("id={}", minute * 10 + hour);

                writeln!(file, "{} {} {} {} {}", timestamp, level, service, message, extra_info)?;
            }
        }
    }

    println!("✅ Logfil 'large_test.log' genereret!");
    println!("   Antal linjer: {}", 3 * 12 * 60);
    
    Ok(())
}
