use crate::Result;
use mlua::{Lua, Table};
use reqwest::Client;
use std::time::Duration;

/// Expose HTTP API to Lua
pub fn expose_http_api(lua: &Lua) -> Result<()> {
    let http_module = lua.create_table()?;

    // http.get(url, options?)
    let http_get =
        lua.create_async_function(|lua, (url, options): (String, Option<Table>)| async move {
            println!("[HTTP] GET request to: {}", url);

            let client = Client::builder()
                .timeout(Duration::from_secs(30))
                .user_agent("Atlas/0.1.0")
                .build()
                .map_err(|e| mlua::Error::external(e))?;

            let mut request = client.get(&url);

            // Parse options if provided
            if let Some(opts) = options {
                // Add custom headers
                if let Ok(headers_table) = opts.get::<Table>("headers") {
                    for pair in headers_table.pairs::<String, String>() {
                        if let Ok((key, value)) = pair {
                            println!("[HTTP] Adding header: {}: {}", key, value);
                            request = request.header(&key, &value);
                        }
                    }
                }

                // Custom timeout
                if let Ok(timeout_ms) = opts.get::<u64>("timeout") {
                    println!("[HTTP] Custom timeout: {}ms", timeout_ms);
                    request = request.timeout(Duration::from_millis(timeout_ms));
                }
            }

            println!("[HTTP] Sending request...");
            let response = request
                .send()
                .await
                .map_err(|e| mlua::Error::external(format!("HTTP request failed: {}", e)))?;

            let status = response.status().as_u16();
            println!("[HTTP] Response status: {}", status);

            // Get headers
            let headers_table = lua.create_table()?;
            for (key, value) in response.headers() {
                if let Ok(value_str) = value.to_str() {
                    headers_table.set(key.as_str(), value_str)?;
                }
            }

            let body = response.text().await.map_err(|e| {
                mlua::Error::external(format!("Failed to read response body: {}", e))
            })?;

            println!("[HTTP] Response body length: {} bytes", body.len());

            // Create response table
            let result = lua.create_table()?;
            result.set("status", status)?;
            result.set("body", body)?;
            result.set("headers", headers_table)?;

            Ok(result)
        })?;

    // http.post(url, options?)
    let http_post =
        lua.create_async_function(|lua, (url, options): (String, Option<Table>)| async move {
            println!("[HTTP] POST request to: {}", url);

            let client = Client::builder()
                .timeout(Duration::from_secs(30))
                .user_agent("Atlas/0.1.0")
                .build()
                .map_err(|e| mlua::Error::external(e))?;

            let mut request = client.post(&url);

            // Parse options if provided
            if let Some(opts) = options {
                // Add body
                if let Ok(body) = opts.get::<String>("body") {
                    println!("[HTTP] Body length: {} bytes", body.len());
                    request = request.body(body);
                }

                // Add custom headers
                if let Ok(headers_table) = opts.get::<Table>("headers") {
                    for pair in headers_table.pairs::<String, String>() {
                        if let Ok((key, value)) = pair {
                            println!("[HTTP] Adding header: {}: {}", key, value);
                            request = request.header(&key, &value);
                        }
                    }
                }

                // Custom timeout
                if let Ok(timeout_ms) = opts.get::<u64>("timeout") {
                    println!("[HTTP] Custom timeout: {}ms", timeout_ms);
                    request = request.timeout(Duration::from_millis(timeout_ms));
                }
            }

            println!("[HTTP] Sending request...");
            let response = request
                .send()
                .await
                .map_err(|e| mlua::Error::external(format!("HTTP request failed: {}", e)))?;

            let status = response.status().as_u16();
            println!("[HTTP] Response status: {}", status);

            // Get headers
            let headers_table = lua.create_table()?;
            for (key, value) in response.headers() {
                if let Ok(value_str) = value.to_str() {
                    headers_table.set(key.as_str(), value_str)?;
                }
            }

            let body = response.text().await.map_err(|e| {
                mlua::Error::external(format!("Failed to read response body: {}", e))
            })?;

            println!("[HTTP] Response body length: {} bytes", body.len());

            // Create response table
            let result = lua.create_table()?;
            result.set("status", status)?;
            result.set("body", body)?;
            result.set("headers", headers_table)?;

            Ok(result)
        })?;

    // http.urlencode(string)
    let urlencode = lua.create_function(|_lua, input: String| {
        let encoded = urlencoding::encode(&input).to_string();
        Ok(encoded)
    })?;

    // http.download(url, filepath)
    let http_download =
        lua.create_async_function(|_lua, (url, filepath): (String, String)| async move {
            println!("[HTTP] Downloading from: {}", url);
            println!("[HTTP] Saving to: {}", filepath);

            let client = Client::builder()
                .timeout(Duration::from_secs(30))
                .user_agent("Atlas/0.1.0")
                .build()
                .map_err(|e| mlua::Error::external(e))?;

            println!("[HTTP] Sending request...");
            let response = client
                .get(&url)
                .send()
                .await
                .map_err(|e| mlua::Error::external(format!("HTTP request failed: {}", e)))?;

            let status = response.status().as_u16();
            println!("[HTTP] Response status: {}", status);

            if status != 200 {
                return Err(mlua::Error::external(format!(
                    "HTTP error: status {}",
                    status
                )));
            }

            // Get binary data
            let bytes = response
                .bytes()
                .await
                .map_err(|e| mlua::Error::external(format!("Failed to read response: {}", e)))?;

            println!("[HTTP] Downloaded {} bytes", bytes.len());

            // Create parent directories if needed
            if let Some(parent) = std::path::Path::new(&filepath).parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    mlua::Error::external(format!("Failed to create directory: {}", e))
                })?;
            }

            // Write to file
            std::fs::write(&filepath, bytes)
                .map_err(|e| mlua::Error::external(format!("Failed to write file: {}", e)))?;

            println!("[HTTP] File saved successfully");

            Ok(std::fs::metadata(&filepath)
                .map_err(|e| mlua::Error::external(e))?
                .len() as i64)
        })?;

    // http.all(urls) - Parallel GET requests
    let http_all = lua.create_async_function(|lua, urls: Vec<String>| async move {
        println!("[HTTP] Executing {} parallel GET requests", urls.len());

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("Atlas/0.1.0")
            .build()
            .map_err(|e| mlua::Error::external(e))?;

        // Spawn all requests concurrently
        let tasks: Vec<_> = urls
            .iter()
            .enumerate()
            .map(|(idx, url)| {
                let client = client.clone();
                let url = url.clone();

                async move {
                    println!("[HTTP ALL] Request {}: {}", idx, url);

                    let response = client
                        .get(&url)
                        .send()
                        .await
                        .map_err(|e| format!("Request failed: {}", e))?;

                    let status = response.status().as_u16();

                    // Get headers
                    let mut headers_map = std::collections::HashMap::new();
                    for (key, value) in response.headers() {
                        if let Ok(value_str) = value.to_str() {
                            headers_map.insert(key.as_str().to_string(), value_str.to_string());
                        }
                    }

                    let body = response
                        .text()
                        .await
                        .map_err(|e| format!("Failed to read body: {}", e))?;

                    println!(
                        "[HTTP ALL] Request {} complete: status {}, {} bytes",
                        idx,
                        status,
                        body.len()
                    );

                    Ok::<_, String>((status, body, headers_map))
                }
            })
            .collect();

        // Wait for all requests to complete
        let mut results = Vec::new();
        for task in tasks {
            results.push(task.await);
        }

        // Convert results to Lua table
        let results_table = lua.create_table()?;

        for (idx, result) in results.into_iter().enumerate() {
            let response_table = lua.create_table()?;

            match result {
                Ok((status, body, headers_map)) => {
                    response_table.set("status", status)?;
                    response_table.set("body", body)?;
                    response_table.set("success", true)?;

                    let headers_table = lua.create_table()?;
                    for (key, value) in headers_map {
                        headers_table.set(key, value)?;
                    }
                    response_table.set("headers", headers_table)?;
                }
                Err(error) => {
                    response_table.set("success", false)?;
                    response_table.set("error", error)?;
                }
            }

            results_table.set(idx + 1, response_table)?;
        }

        println!("[HTTP ALL] All {} requests completed", urls.len());
        Ok(results_table)
    })?;

    // http.batch(requests) - Parallel requests with full control
    let http_batch = lua.create_async_function(|lua, requests: Vec<Table>| async move {
        println!(
            "[HTTP] Executing {} parallel batch requests",
            requests.len()
        );

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("Atlas/0.1.0")
            .build()
            .map_err(|e| mlua::Error::external(e))?;

        // Parse request configurations
        let mut request_configs = Vec::new();
        for (idx, req_table) in requests.iter().enumerate() {
            let method = req_table
                .get::<String>("method")
                .unwrap_or_else(|_| "GET".to_string())
                .to_uppercase();

            let url: String = req_table.get("url").map_err(|_| {
                mlua::Error::external(format!("Request {}: missing 'url' field", idx))
            })?;

            let body = req_table.get::<Option<String>>("body").ok().flatten();

            let mut headers = std::collections::HashMap::new();
            if let Ok(headers_table) = req_table.get::<Table>("headers") {
                for pair in headers_table.pairs::<String, String>() {
                    if let Ok((key, value)) = pair {
                        headers.insert(key, value);
                    }
                }
            }

            let timeout_ms = req_table.get::<Option<u64>>("timeout").ok().flatten();

            request_configs.push((method, url, body, headers, timeout_ms));
        }

        // Spawn all requests concurrently
        let tasks: Vec<_> = request_configs
            .into_iter()
            .enumerate()
            .map(|(idx, (method, url, body, headers, timeout_ms))| {
                let client = client.clone();

                async move {
                    println!("[HTTP BATCH] Request {}: {} {}", idx, method, url);

                    let mut request = match method.as_str() {
                        "GET" => client.get(&url),
                        "POST" => client.post(&url),
                        "PUT" => client.put(&url),
                        "DELETE" => client.delete(&url),
                        "PATCH" => client.patch(&url),
                        _ => return Err(format!("Unsupported method: {}", method)),
                    };

                    // Add headers
                    for (key, value) in headers {
                        request = request.header(&key, &value);
                    }

                    // Add body for POST/PUT/PATCH
                    if let Some(body_str) = body {
                        request = request.body(body_str);
                    }

                    // Custom timeout
                    if let Some(timeout) = timeout_ms {
                        request = request.timeout(Duration::from_millis(timeout));
                    }

                    let response = request
                        .send()
                        .await
                        .map_err(|e| format!("Request failed: {}", e))?;

                    let status = response.status().as_u16();

                    // Get headers
                    let mut headers_map = std::collections::HashMap::new();
                    for (key, value) in response.headers() {
                        if let Ok(value_str) = value.to_str() {
                            headers_map.insert(key.as_str().to_string(), value_str.to_string());
                        }
                    }

                    let body = response
                        .text()
                        .await
                        .map_err(|e| format!("Failed to read body: {}", e))?;

                    println!(
                        "[HTTP BATCH] Request {} complete: status {}, {} bytes",
                        idx,
                        status,
                        body.len()
                    );

                    Ok::<_, String>((status, body, headers_map))
                }
            })
            .collect();

        // Wait for all requests to complete
        let mut results = Vec::new();
        for task in tasks {
            results.push(task.await);
        }

        // Convert results to Lua table
        let results_table = lua.create_table()?;

        for (idx, result) in results.into_iter().enumerate() {
            let response_table = lua.create_table()?;

            match result {
                Ok((status, body, headers_map)) => {
                    response_table.set("status", status)?;
                    response_table.set("body", body)?;
                    response_table.set("success", true)?;

                    let headers_table = lua.create_table()?;
                    for (key, value) in headers_map {
                        headers_table.set(key, value)?;
                    }
                    response_table.set("headers", headers_table)?;
                }
                Err(error) => {
                    response_table.set("success", false)?;
                    response_table.set("error", error)?;
                }
            }

            results_table.set(idx + 1, response_table)?;
        }

        println!("[HTTP BATCH] All {} requests completed", requests.len());
        Ok(results_table)
    })?;

    http_module.set("get", http_get)?;
    http_module.set("post", http_post)?;
    http_module.set("urlencode", urlencode)?;
    http_module.set("download", http_download)?;
    http_module.set("all", http_all)?;
    http_module.set("batch", http_batch)?;

    lua.globals().set("http", http_module)?;

    println!(
        "[HTTP API] Exposed http.get, http.post, http.download, http.urlencode, http.all, http.batch"
    );

    Ok(())
}
