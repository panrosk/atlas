use plugins::AtlasRuntime;

#[tokio::test]
async fn test_http_module_exists() {
    println!("🧪 Testing HTTP module exists...");
    let runtime = AtlasRuntime::new().unwrap();

    let has_http: bool = runtime.eval("type(http) == 'table'").unwrap();
    println!(
        "✓ http module type: {}",
        if has_http { "table" } else { "not found" }
    );
    assert!(has_http);
}

#[tokio::test]
async fn test_http_get_function_exists() {
    println!("🧪 Testing http.get function exists...");
    let runtime = AtlasRuntime::new().unwrap();

    let has_get: bool = runtime.eval("type(http.get) == 'function'").unwrap();
    println!(
        "✓ http.get type: {}",
        if has_get { "function" } else { "not found" }
    );
    assert!(has_get);
}

#[tokio::test]
async fn test_http_get_simple_request() {
    println!("🧪 Testing simple HTTP GET request...");
    let runtime = AtlasRuntime::new().unwrap();

    println!("📡 Making request to https://httpbin.org/json");
    runtime
        .execute_async(
            r#"
        print("🔄 Calling http.get...")
        response = http.get("https://httpbin.org/json")
        print("✓ Response received, status: " .. response.status)
        print("✓ Body length: " .. #response.body)
    "#,
        )
        .await
        .unwrap();

    let status: i32 = runtime.eval("response.status").unwrap();
    println!("✓ Status code: {}", status);
    assert_eq!(status, 200);

    let has_body: bool = runtime.eval("type(response.body) == 'string'").unwrap();
    println!("✓ Body is string: {}", has_body);
    assert!(has_body);
}

#[tokio::test]
async fn test_http_urlencode() {
    println!("🧪 Testing URL encoding helper...");
    let runtime = AtlasRuntime::new().unwrap();

    let encoded: String = runtime.eval(r#"http.urlencode("hello world")"#).unwrap();
    println!("✓ Encoded 'hello world': {}", encoded);
    assert_eq!(encoded, "hello%20world");
}

#[tokio::test]
async fn test_plugin_http_flow() {
    println!("🧪 Testing full plugin HTTP flow...");
    let runtime = AtlasRuntime::new().unwrap();

    println!("📝 Defining plugin function...");
    runtime
        .execute(
            r#"
        function fetch_book_info(isbn)
            print("📚 Fetching book info for ISBN: " .. isbn)
            print("📡 Making HTTP request...")

            local response = http.get("https://httpbin.org/json")
            print("✓ Response status: " .. response.status)

            if response.status ~= 200 then
                return nil, "HTTP error: " .. response.status
            end

            return {
                title = "Test Book",
                isbn = isbn,
                fetched = true
            }
        end
    "#,
        )
        .unwrap();

    println!("🔄 Calling plugin function...");
    let result: mlua::Table = runtime
        .call_function("fetch_book_info", "9780132350884")
        .await
        .unwrap();

    let title: String = result.get("title").unwrap();
    println!("✓ Title: {}", title);

    assert_eq!(title, "Test Book");
}

#[tokio::test]
async fn test_http_download() {
    println!("🧪 Testing http.download() for binary files...");
    let runtime = AtlasRuntime::new().unwrap();

    // Create temp directory for test
    let temp_dir = std::env::temp_dir().join("atlas_plugin_test");
    std::fs::create_dir_all(&temp_dir).unwrap();

    let test_file = temp_dir.join("test_image.jpg");
    let test_file_str = test_file.to_str().unwrap().to_string();

    println!("📥 Downloading test image to: {}", test_file_str);

    // Download a small test image from httpbin
    runtime
        .execute_async(&format!(
            r#"
        print("🔄 Calling http.download...")
        size = http.download("https://httpbin.org/image/jpeg", "{}")
        print("✓ Downloaded " .. size .. " bytes")
    "#,
            test_file_str
        ))
        .await
        .unwrap();

    let size: i64 = runtime.eval("size").unwrap();
    println!("✓ File size: {} bytes", size);

    // Verify file exists and has content
    assert!(test_file.exists(), "Downloaded file should exist");
    let metadata = std::fs::metadata(&test_file).unwrap();
    assert!(metadata.len() > 0, "Downloaded file should not be empty");
    assert_eq!(metadata.len() as i64, size, "Size should match");

    println!("✓ File verified successfully");

    // Cleanup
    std::fs::remove_file(&test_file).ok();
}

#[tokio::test]
async fn test_download_book_cover() {
    println!("🧪 Testing real book cover download...");
    let runtime = AtlasRuntime::new().unwrap();

    let temp_dir = std::env::temp_dir().join("atlas_plugin_test");
    std::fs::create_dir_all(&temp_dir).unwrap();

    let cover_file = temp_dir.join("book_cover.jpg");
    let cover_file_str = cover_file.to_str().unwrap().to_string();

    println!("📚 Downloading Clean Code cover...");

    // Download actual book cover from OpenLibrary
    runtime
        .execute_async(&format!(
            r#"
        print("📡 Fetching cover from OpenLibrary...")
        local isbn = "9780132350884"
        local url = "https://covers.openlibrary.org/b/isbn/" .. isbn .. "-L.jpg"
        print("🔄 URL: " .. url)

        size = http.download(url, "{}")
        print("✓ Cover downloaded: " .. size .. " bytes")
    "#,
            cover_file_str
        ))
        .await
        .unwrap();

    let size: i64 = runtime.eval("size").unwrap();
    println!("✓ Cover size: {} bytes", size);

    // Verify it's a real image file
    assert!(cover_file.exists());
    assert!(size > 1000, "Cover should be at least 1KB");

    println!("✓ Book cover downloaded successfully!");

    // Cleanup
    std::fs::remove_file(&cover_file).ok();
}

#[tokio::test]
async fn test_http_all_parallel_requests() {
    println!("🧪 Testing http.all() for parallel GET requests...");
    let runtime = AtlasRuntime::new().unwrap();

    println!("📡 Making 3 parallel requests...");
    runtime
        .execute_async(
            r#"
        print("🔄 Calling http.all with 3 URLs...")
        local start_time = os.clock()

        results = http.all({
            "https://httpbin.org/delay/1",
            "https://httpbin.org/delay/1",
            "https://httpbin.org/delay/1"
        })

        local elapsed = os.clock() - start_time
        print(string.format("✓ All requests completed in %.2f seconds", elapsed))
        print("✓ Number of results: " .. #results)

        -- Check all succeeded
        for i, result in ipairs(results) do
            print(string.format("  Result %d: status=%d, success=%s, body_size=%d",
                i, result.status, tostring(result.success), #result.body))
        end
    "#,
        )
        .await
        .unwrap();

    // Verify we got 3 results
    let results: mlua::Table = runtime.eval("results").unwrap();
    let count = results.len().unwrap() as usize;
    println!("✓ Received {} results", count);
    assert_eq!(count, 3);

    // Verify all succeeded
    for i in 1..=3 {
        let result: mlua::Table = results.get(i).unwrap();
        let success: bool = result.get("success").unwrap();
        let status: u16 = result.get("status").unwrap();
        println!("✓ Result {}: success={}, status={}", i, success, status);
        assert!(success);
        assert_eq!(status, 200);
    }

    println!("✓ All parallel requests succeeded!");
}

#[tokio::test]
async fn test_http_all_handles_errors() {
    println!("🧪 Testing http.all() error handling...");
    let runtime = AtlasRuntime::new().unwrap();

    println!("📡 Making requests with one invalid URL...");
    runtime
        .execute_async(
            r#"
        print("🔄 Calling http.all with mixed valid/invalid URLs...")

        results = http.all({
            "https://httpbin.org/status/200",
            "https://invalid-domain-that-does-not-exist-12345.com",
            "https://httpbin.org/status/404"
        })

        print("✓ Completed with results:")
        for i, result in ipairs(results) do
            if result.success then
                print(string.format("  Result %d: ✓ success (status %d)", i, result.status))
            else
                print(string.format("  Result %d: ✗ failed (%s)", i, result.error))
            end
        end
    "#,
        )
        .await
        .unwrap();

    let results: mlua::Table = runtime.eval("results").unwrap();
    let count = results.len().unwrap() as usize;
    assert_eq!(count, 3);

    // First request should succeed
    let result1: mlua::Table = results.get(1).unwrap();
    let success1: bool = result1.get("success").unwrap();
    assert!(success1);

    // Second request should fail (invalid domain)
    let result2: mlua::Table = results.get(2).unwrap();
    let success2: bool = result2.get("success").unwrap();
    assert!(!success2);

    // Third request should succeed (even with 404 status)
    let result3: mlua::Table = results.get(3).unwrap();
    let success3: bool = result3.get("success").unwrap();
    assert!(success3);

    println!("✓ Error handling works correctly!");
}

#[tokio::test]
async fn test_http_batch_parallel_requests() {
    println!("🧪 Testing http.batch() for complex parallel requests...");
    let runtime = AtlasRuntime::new().unwrap();

    println!("📡 Making batch requests with different methods...");
    runtime
        .execute_async(
            r#"
        print("🔄 Calling http.batch with mixed requests...")

        results = http.batch({
            {method = "GET", url = "https://httpbin.org/get"},
            {method = "POST", url = "https://httpbin.org/post", body = "test data"},
            {method = "GET", url = "https://httpbin.org/status/201"},
            {method = "PUT", url = "https://httpbin.org/put", body = '{"key": "value"}'}
        })

        print("✓ Batch completed:")
        for i, result in ipairs(results) do
            if result.success then
                print(string.format("  Request %d: ✓ status %d, %d bytes",
                    i, result.status, #result.body))
            else
                print(string.format("  Request %d: ✗ %s", i, result.error))
            end
        end
    "#,
        )
        .await
        .unwrap();

    let results: mlua::Table = runtime.eval("results").unwrap();
    let count = results.len().unwrap() as usize;
    println!("✓ Received {} results", count);
    assert_eq!(count, 4);

    // Verify GET request
    let result1: mlua::Table = results.get(1).unwrap();
    let success1: bool = result1.get("success").unwrap();
    let status1: u16 = result1.get("status").unwrap();
    println!("✓ GET request: success={}, status={}", success1, status1);
    assert!(success1);
    assert_eq!(status1, 200);

    // Verify POST request
    let result2: mlua::Table = results.get(2).unwrap();
    let success2: bool = result2.get("success").unwrap();
    let status2: u16 = result2.get("status").unwrap();
    println!("✓ POST request: success={}, status={}", success2, status2);
    assert!(success2);
    assert_eq!(status2, 200);

    // Verify status 201
    let result3: mlua::Table = results.get(3).unwrap();
    let success3: bool = result3.get("success").unwrap();
    let status3: u16 = result3.get("status").unwrap();
    println!(
        "✓ Status 201 request: success={}, status={}",
        success3, status3
    );
    assert!(success3);
    assert_eq!(status3, 201);

    // Verify PUT request
    let result4: mlua::Table = results.get(4).unwrap();
    let success4: bool = result4.get("success").unwrap();
    let status4: u16 = result4.get("status").unwrap();
    println!("✓ PUT request: success={}, status={}", success4, status4);
    assert!(success4);
    assert_eq!(status4, 200);

    println!("✓ All batch requests succeeded!");
}

#[tokio::test]
async fn test_http_batch_with_headers() {
    println!("🧪 Testing http.batch() with custom headers...");
    let runtime = AtlasRuntime::new().unwrap();

    runtime
        .execute_async(
            r#"
        print("🔄 Sending batch requests with custom headers...")

        results = http.batch({
            {
                method = "GET",
                url = "https://httpbin.org/headers",
                headers = {
                    ["X-Custom-Header"] = "test-value",
                    ["User-Agent"] = "AtlasPlugin/1.0"
                }
            }
        })

        print("✓ Request completed")
        if results[1].success then
            print("  Status: " .. results[1].status)
            print("  Response length: " .. #results[1].body)
        end
    "#,
        )
        .await
        .unwrap();

    let results: mlua::Table = runtime.eval("results").unwrap();
    let result1: mlua::Table = results.get(1).unwrap();
    let success: bool = result1.get("success").unwrap();

    println!("✓ Custom headers test: success={}", success);
    assert!(success);
}

#[tokio::test]
async fn test_concurrent_performance() {
    println!("🧪 Testing concurrent vs sequential performance...");
    let runtime = AtlasRuntime::new().unwrap();

    println!("⏱️  Running performance comparison...");
    runtime
        .execute_async(
            r#"
        print("📊 Performance Test:")
        print(string.rep("=", 60))

        -- Sequential requests
        print("🔄 Sequential: Making 3 requests one by one...")
        local seq_start = os.clock()
        local r1 = http.get("https://httpbin.org/delay/1")
        local r2 = http.get("https://httpbin.org/delay/1")
        local r3 = http.get("https://httpbin.org/delay/1")
        local seq_time = os.clock() - seq_start
        print(string.format("  ✓ Sequential completed in %.2f seconds", seq_time))

        -- Parallel requests
        print("🔄 Parallel: Making 3 requests concurrently...")
        local par_start = os.clock()
        local results = http.all({
            "https://httpbin.org/delay/1",
            "https://httpbin.org/delay/1",
            "https://httpbin.org/delay/1"
        })
        local par_time = os.clock() - par_start
        print(string.format("  ✓ Parallel completed in %.2f seconds", par_time))

        local speedup = seq_time / par_time
        print(string.rep("=", 60))
        print(string.format("📈 Speedup: %.2fx faster", speedup))
        print(string.rep("=", 60))

        performance_ratio = speedup
    "#,
        )
        .await
        .unwrap();

    let speedup: f64 = runtime.eval("performance_ratio").unwrap();
    println!("✓ Concurrent requests were {:.2}x faster", speedup);

    // Parallel should be at least 2x faster (allowing for network overhead)
    assert!(
        speedup > 2.0,
        "Parallel requests should be significantly faster"
    );
}
