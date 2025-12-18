use chrono::{Local, NaiveTime, Timelike};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;
use reqwest::Client;

const DAI_PATH: &str = "target/release/dai"; // Adjust for debug/release
const RESTART_TIME: &str = "03:00";
const CONN_CHECK_INTERVAL: u64 = 30;
const CONN_RETRY_INTERVAL: u64 = 5;

struct Agent {
    server_url: String,
    client: Client,
}

impl Agent {
    fn new(server_url: String) -> Self {
        Self {
            server_url,
            client: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
        }
    }

    async fn is_server_alive(&self) -> bool {
        match self.client.get(&self.server_url).send().await {
            Ok(response) => {
                match response.status().as_u16() {
                    200 => true,
                    403 => {
                        println!("403 Forbidden. Should you use HTTPS connection?");
                        false
                    }
                    _ => false,
                }
            }
            Err(_) => false,
        }
    }

    fn restart_da(&self, proc: Option<Child>) -> std::io::Result<Child> {
        // Kill existing process
        if let Some(mut p) = proc {
            let _ = p.kill();
            println!("Kill existed DA. DA Restarting ...");
        }

        // Start new process
        println!("Starting DAI: {}", DAI_PATH);
        let child = Command::new(DAI_PATH)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()?;

        Ok(child)
    }

    fn check_time(&self, restart_time: &str) -> bool {
        let second_delta = 600; // 10 minutes window

        if let Ok(rt) = NaiveTime::parse_from_str(restart_time, "%H:%M") {
            let now_t = Local::now().time();
            
            let rt_secs = rt.num_seconds_from_midnight();
            let now_secs = now_t.num_seconds_from_midnight();
            
            if rt_secs <= now_secs && rt_secs + second_delta > now_secs {
                return true;
            }
        } else {
            eprintln!("Please specify a correct RestartTime format.");
        }
        
        false
    }

    async fn run(&self) {
        let mut dead_count = 0;
        let mut restart_flag = false;
        let mut proc = self.restart_da(None).expect("Failed to start DA");

        loop {
            if self.is_server_alive().await {
                // Server is alive
                if dead_count > 2 {
                    proc = self.restart_da(Some(proc)).expect("Failed to restart DA");
                }
                dead_count = 0;

                // Check if process is still running
                match proc.try_wait() {
                    Ok(Some(status)) => {
                        println!("DA is dead. ReturnCode: {:?}", status.code());
                        proc = self.restart_da(None).expect("Failed to restart DA");
                    }
                    Ok(None) => {
                        // Process still running
                    }
                    Err(e) => {
                        eprintln!("Error checking process: {}", e);
                    }
                }

                // Check restart time
                if !RESTART_TIME.is_empty() && self.check_time(RESTART_TIME) {
                    if !restart_flag {
                        restart_flag = true;
                        proc = self.restart_da(Some(proc)).expect("Failed to restart DA");
                    }
                } else if restart_flag {
                    restart_flag = false;
                }

                thread::sleep(Duration::from_secs(CONN_CHECK_INTERVAL));
            } else {
                println!(
                    "[{}] Connection loss. Retry after {} second.",
                    Local::now().format("%Y-%m-%d %H:%M:%S"),
                    CONN_RETRY_INTERVAL
                );
                dead_count += 1;
                thread::sleep(Duration::from_secs(CONN_RETRY_INTERVAL));
            }
        }
    }
}

#[tokio::main]
async fn main() {
    // Default server URL - should be read from config
    let server_url = std::env::var("SERVER_URL")
        .unwrap_or_else(|_| "http://localhost:9999".to_string());

    println!("Agent starting...");
    println!("Monitoring server: {}", server_url);
    println!("DAI path: {}", DAI_PATH);

    let agent = Agent::new(server_url);
    agent.run().await;
}

