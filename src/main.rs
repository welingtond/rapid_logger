use std::thread::sleep;

use tokio ;
use thirtyfour::prelude::* ;

use std::time::Duration;
use std::process::Command;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let username = std::env::var("RGUSERNAME").expect("msg: USERNAME environment variable not set");
    let password = std::env::var("RGPASSWORD").expect("msg: PASSWORD environment variable not set");
    let mut handl3s = Vec::new();

    // Initialize the WebDriver client for firefox
    let caps = DesiredCapabilities::firefox();
    let pid_gecko: u32 = start_gecko_driver().await?;
    sleep(Duration::from_secs(3)); // Wait for the geckodriver to start
    
    println!("GeckoDriver started with PID: {}", pid_gecko);

    let driver = WebDriver::new("http://localhost:4444", caps).await?;
    println!("WebDriver client initialized");

    // Navigate to a web page
    driver.get("https://rapidgator.net/auth/login").await?;
    println!("Result: {}" , driver.title().await?);

/*     let login_button = driver.find(By::Id("login")).await?;
    login_button.click().await?;
    println!("Clicked on the login element"); */

    let username_input = driver.find(By::Id("LoginForm_email")).await?;
    username_input.send_keys(username).await?;

    let password_input = driver.find(By::Id("LoginForm_password")).await?;
    password_input.send_keys(password).await?;

    let submit_button = driver.find(By::Css(".btn")).await?;
    submit_button.click().await?;

    sleep(Duration::from_secs(3));

// Read from stdin, one line at a time
    let mut input = String::new();

    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    while input.is_empty() == false { 
        driver.get(input.trim()).await?;
        let download_link = driver.find(By::ClassName("btm")).await?;
        //let download_link = driver.find(By::Css("div.text-block:nth-child(1) > div:nth-child(1) > p:nth-child(1) > a:nth-child(2)")).await?;
        //println!("Download link found: {:?}", &download_link.attr("href").await?);
        //let reference = download_link.find(By::Tag("a")).await.unwrap().attr("href").await.unwrap().unwrap();
        let reference = download_link.find(By::Tag("a")).await.unwrap().text().await.unwrap().clone();
        let output_name = download_link.find(By::Tag("a")).await.unwrap().attr("href").await.unwrap().unwrap();

        handl3s.push(tokio::task::spawn(roda_lynx(output_name, reference)));

        input.clear();
        std::io::stdin().read_line(&mut input).expect("Failed to read line");
    }

    for handl3 in handl3s {
        handl3.await.expect("Failed to execute download command");
    }
    
    driver.quit().await?;
    stop_gecko_driver(pid_gecko).await?;
    Ok(())
    
}

async fn start_gecko_driver() -> Result<u32, Box<dyn std::error::Error>> {
    // Start the geckodriver process
    let command = tokio::process::Command::new("geckodriver")
    .arg("--port")
    .arg("4444")
    .spawn()
    .expect("Failed to start geckodriver");
    
    // Return the process ID of the geckodriver
    match command.id() {
        Some(pid) => Ok(pid),
        None => Err("Failed to get geckodriver process ID".into()),
    }
}

//Stop the geckodriver process using the process ID supplied on call function
async fn stop_gecko_driver(pid: u32) -> Result<(), Box<dyn std::error::Error>> {
    // Create a command to kill the geckodriver process
    let mut command = tokio::process::Command::new("kill");
    command.arg(pid.to_string());
    // Execute the command to stop the geckodriver
    let status = command.status().await?;
    if status.success() {
        println!("GeckoDriver stopped successfully");
        Ok(())
    } else {
        Err("Failed to stop GeckoDriver".into())
    }
}

async fn roda_lynx(linha: String, output_name: String) {
    Command::new("wget")
    .args(["--background",
    "--quiet",
    "--user-agent=\"\"",
    "-O", &output_name,
    "-o", "/dev/null",
    &linha])
    .spawn()
    .expect("Failed to start wget command");
}