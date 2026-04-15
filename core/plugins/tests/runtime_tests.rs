use plugins::AtlasRuntime;

#[test]
fn test_create_runtime() {
    let runtime = AtlasRuntime::new().unwrap();
    // Runtime should be created successfully
    let loadfile: mlua::Value = runtime.lua().globals().get("loadfile").unwrap();
    assert!(loadfile.is_nil());
}

#[test]
fn test_execute_simple_code() {
    let runtime = AtlasRuntime::new().unwrap();
    runtime.execute("x = 42").unwrap();

    let x: i32 = runtime.lua().globals().get("x").unwrap();
    assert_eq!(x, 42);
}

#[test]
fn test_eval_expression() {
    let runtime = AtlasRuntime::new().unwrap();
    let result: i32 = runtime.eval("2 + 2").unwrap();
    assert_eq!(result, 4);
}

#[test]
fn test_eval_string_concatenation() {
    let runtime = AtlasRuntime::new().unwrap();
    let result: String = runtime.eval(r#""Hello, " .. "World""#).unwrap();
    assert_eq!(result, "Hello, World");
}

#[test]
fn test_sandbox_blocks_loadfile() {
    let runtime = AtlasRuntime::new().unwrap();
    let result = runtime.execute("loadfile('test.lua')");
    assert!(result.is_err());
}

#[test]
fn test_sandbox_blocks_dofile() {
    let runtime = AtlasRuntime::new().unwrap();
    let result = runtime.execute("dofile('test.lua')");
    assert!(result.is_err());
}

#[test]
fn test_sandbox_blocks_io() {
    let runtime = AtlasRuntime::new().unwrap();
    let result = runtime.execute("io.open('test.txt')");
    assert!(result.is_err());
}

#[test]
fn test_sandbox_blocks_os_execute() {
    let runtime = AtlasRuntime::new().unwrap();
    let result = runtime.execute("os.execute('ls')");
    assert!(result.is_err());
}

#[test]
fn test_sandbox_allows_safe_os_functions() {
    let runtime = AtlasRuntime::new().unwrap();
    // os.time should still work
    let result: f64 = runtime.eval("os.time()").unwrap();
    assert!(result > 0.0);
}

#[test]
fn test_math_library_available() {
    let runtime = AtlasRuntime::new().unwrap();
    let result: f64 = runtime.eval("math.sqrt(16)").unwrap();
    assert_eq!(result, 4.0);
}

#[test]
fn test_string_library_available() {
    let runtime = AtlasRuntime::new().unwrap();
    let result: String = runtime.eval(r#"string.upper("hello")"#).unwrap();
    assert_eq!(result, "HELLO");
}

#[test]
fn test_table_library_available() {
    let runtime = AtlasRuntime::new().unwrap();
    runtime
        .execute(
            r#"
        local t = {1, 2, 3}
        table.insert(t, 4)
        count = #t
    "#,
        )
        .unwrap();

    let count: i32 = runtime.lua().globals().get("count").unwrap();
    assert_eq!(count, 4);
}

#[tokio::test]
async fn test_call_function() {
    let runtime = AtlasRuntime::new().unwrap();

    // Define a function
    runtime
        .execute(
            r#"
        function greet(name)
            return "Hello, " .. name
        end
    "#,
        )
        .unwrap();

    // Call it
    let result: String = runtime.call_function("greet", "World").await.unwrap();
    assert_eq!(result, "Hello, World");
}

#[tokio::test]
async fn test_call_function_with_multiple_args() {
    let runtime = AtlasRuntime::new().unwrap();

    runtime
        .execute(
            r#"
        function add(a, b)
            return a + b
        end
    "#,
        )
        .unwrap();

    let result: i32 = runtime.call_function("add", (10, 32)).await.unwrap();
    assert_eq!(result, 42);
}

#[tokio::test]
async fn test_call_function_returns_table() {
    let runtime = AtlasRuntime::new().unwrap();

    runtime
        .execute(
            r#"
        function create_person(name, age)
            return {name = name, age = age}
        end
    "#,
        )
        .unwrap();

    let result: mlua::Table = runtime
        .call_function("create_person", ("Alice", 30))
        .await
        .unwrap();
    let name: String = result.get("name").unwrap();
    let age: i32 = result.get("age").unwrap();

    assert_eq!(name, "Alice");
    assert_eq!(age, 30);
}

#[test]
fn test_json_available() {
    let runtime = AtlasRuntime::new().unwrap();

    // Check that json is available
    let has_json: bool = runtime.eval("type(json) == 'table'").unwrap();
    assert!(has_json);
}

#[test]
fn test_json_encode() {
    let runtime = AtlasRuntime::new().unwrap();

    // Test basic encode functionality
    let encoded: String = runtime
        .eval(r#"json.encode({title = "Clean Code"})"#)
        .unwrap();
    assert!(encoded.contains("title"));
    assert!(encoded.contains("Clean Code"));
}

#[test]
fn test_plugin_execution_full_flow() {
    let runtime = AtlasRuntime::new().unwrap();

    // Simulate a plugin that fetches metadata
    runtime
        .execute(
            r#"
        function fetch_by_isbn(isbn)
            -- In real plugin, this would call http.get()
            -- For now, return mock data
            return {
                title = "Test Book",
                isbn = isbn,
                author = "Test Author"
            }
        end
    "#,
        )
        .unwrap();

    // Get the function
    let fetch: mlua::Function = runtime.lua().globals().get("fetch_by_isbn").unwrap();
    let result: mlua::Table = fetch.call("9780132350884").unwrap();

    let title: String = result.get("title").unwrap();
    let isbn: String = result.get("isbn").unwrap();

    assert_eq!(title, "Test Book");
    assert_eq!(isbn, "9780132350884");
}
