-- OpenLibrary Plugin for Atlas
-- Fetches book metadata and covers from OpenLibrary.org

local OpenLibrary = {}

--- Plugin help documentation (required for all plugins)
function OpenLibrary.help()
    return {
        name = "OpenLibrary",
        version = "1.0.0",
        description = "Fetch book metadata and covers from OpenLibrary.org API",
        author = "Atlas Team",
        functions = {
            {
                name = "help",
                description = "Display this help information",
                returns = "table - Plugin documentation"
            },
            {
                name = "fetch_by_isbn",
                params = {"isbn (string)"},
                description = "Fetch complete book metadata by ISBN from OpenLibrary",
                returns = "table - Book metadata including title, authors, cover URL",
                example = 'local data = OpenLibrary.fetch_by_isbn("9780132350884")'
            },
            {
                name = "download_cover",
                params = {"isbn (string)", "save_path (string)"},
                description = "Download book cover image by ISBN",
                returns = "table - Cover info (path, size, url) or nil on error",
                example = 'local cover = OpenLibrary.download_cover("9780132350884", "./covers/book.jpg")'
            },
            {
                name = "search",
                params = {"title (string)", "author (string, optional)"},
                description = "Search for books by title and optionally by author",
                returns = "table - Array of search results",
                example = 'local results = OpenLibrary.search("Clean Code", "Robert Martin")'
            },
            {
                name = "fetch_complete",
                params = {"isbn (string)", "covers_dir (string)"},
                description = "Complete workflow: fetch metadata and download cover in one call",
                returns = "table - Complete book data with cover path",
                example = 'local book = OpenLibrary.fetch_complete("9780132350884", "./covers")'
            },
            {
                name = "update_book_cover",
                params = {"isbn (string)", "covers_dir (string)"},
                description = "Update cover for an existing book in Atlas database",
                returns = "boolean - success, string - error message if failed",
                example = 'local ok, err = OpenLibrary.update_book_cover("9780132350884", "./covers")'
            }
        },
        dependencies = {
            "http.get - HTTP client for API requests",
            "http.download - File download support",
            "http.urlencode - URL encoding utility",
            "book.get_by_isbn - Atlas book database (optional)",
            "book.update_cover - Atlas database updates (optional)"
        },
        examples = {
            [[
-- Fetch book metadata
local book = OpenLibrary.fetch_by_isbn("9780132350884")
print(book.title)  -- "Clean Code"
print(book.cover_url)
            ]],
            [[
-- Update cover for existing book
local ok, err = OpenLibrary.update_book_cover("9780132350884", "./covers")
if ok then
    print("Cover updated!")
else
    print("Error: " .. err)
end
            ]]
        }
    }
end

--- Fetch book metadata by ISBN
function OpenLibrary.fetch_by_isbn(isbn)
    print("📚 [OpenLibrary] Fetching metadata for ISBN: " .. isbn)

    local url = "https://openlibrary.org/isbn/" .. isbn .. ".json"
    print("🔄 [OpenLibrary] URL: " .. url)

    local response = http.get(url)

    if response.status ~= 200 then
        print("❌ [OpenLibrary] API error: " .. response.status)
        return nil, "API returned status " .. response.status
    end

    print("✓ [OpenLibrary] Response received")

    -- In a real plugin, we'd use json.decode here
    -- For now, return mock data with the actual response
    local data = json.decode(response.body)

    return {
        title = data.title or "Unknown",
        authors = data.authors or {},
        isbn = isbn,
        isbn13 = data.isbn_13 and data.isbn_13[1] or nil,
        description = data.description or nil,
        publisher = data.publishers and data.publishers[1] or nil,
        publication_date = data.publish_date or nil,
        page_count = data.number_of_pages or nil,
        cover_url = "https://covers.openlibrary.org/b/isbn/" .. isbn .. "-L.jpg"
    }
end

--- Download book cover by ISBN
function OpenLibrary.download_cover(isbn, save_path)
    print("📥 [OpenLibrary] Downloading cover for ISBN: " .. isbn)

    local url = "https://covers.openlibrary.org/b/isbn/" .. isbn .. "-L.jpg"
    print("🔄 [OpenLibrary] Cover URL: " .. url)

    local size = http.download(url, save_path)

    if size > 0 then
        print("✓ [OpenLibrary] Cover downloaded: " .. size .. " bytes")
        return {
            path = save_path,
            size = size,
            url = url
        }
    else
        print("❌ [OpenLibrary] Cover download failed")
        return nil, "Failed to download cover"
    end
end

--- Search books by title and optional author
function OpenLibrary.search(title, author)
    print("🔍 [OpenLibrary] Searching for: " .. title)

    local query = http.urlencode(title)
    if author then
        query = query .. "+" .. http.urlencode(author)
        print("🔍 [OpenLibrary] With author: " .. author)
    end

    local url = "https://openlibrary.org/search.json?q=" .. query
    print("🔄 [OpenLibrary] Search URL: " .. url)

    local response = http.get(url)

    if response.status ~= 200 then
        print("❌ [OpenLibrary] Search error: " .. response.status)
        return nil, "Search failed with status " .. response.status
    end

    print("✓ [OpenLibrary] Search results received")

    -- Parse response (in real plugin, use proper JSON parser)
    local data = json.decode(response.body)
    local results = {}

    -- Mock: return placeholder results
    -- In real implementation, iterate over data.docs
    print("✓ [OpenLibrary] Found results")

    return results
end

--- Complete workflow: fetch metadata and download cover
function OpenLibrary.fetch_complete(isbn, covers_dir)
    print("📖 [OpenLibrary] Complete fetch for ISBN: " .. isbn)

    -- 1. Fetch metadata
    local metadata, err = OpenLibrary.fetch_by_isbn(isbn)
    if not metadata then
        return nil, err
    end

    -- 2. Download cover
    local cover_path = covers_dir .. "/" .. isbn .. ".jpg"
    local cover_info, cover_err = OpenLibrary.download_cover(isbn, cover_path)

    if cover_info then
        metadata.cover_path = cover_info.path
        metadata.cover_size = cover_info.size
    else
        print("⚠ [OpenLibrary] Cover download failed, continuing without it")
    end

    print("✓ [OpenLibrary] Complete fetch done")
    return metadata
end

--- Update cover for a book in Atlas database
--- @param isbn string The ISBN of the book to update
--- @param covers_dir string Directory to save the cover image
--- @return boolean success, string? error
function OpenLibrary.update_book_cover(isbn, covers_dir)
    print("🔄 [OpenLibrary] Updating book cover for ISBN: " .. isbn)

    -- 1. Check if book exists in database
    local existing_book = book.get_by_isbn(isbn)
    if not existing_book then
        print("❌ [OpenLibrary] Book not found in database for ISBN: " .. isbn)
        return false, "Book not found in database"
    end

    print("📖 [OpenLibrary] Book found: " .. existing_book.title)

    -- 2. Download the cover
    local cover_path = covers_dir .. "/" .. isbn .. ".jpg"
    local cover_url = "https://covers.openlibrary.org/b/isbn/" .. isbn .. "-L.jpg"

    local cover_info, err = OpenLibrary.download_cover(isbn, cover_path)
    if not cover_info then
        print("❌ [OpenLibrary] Failed to download cover: " .. (err or "unknown error"))
        return false, err
    end

    -- 3. Update book in database
    print("💾 [OpenLibrary] Updating database...")
    local success = book.update_cover(isbn, cover_path, cover_url)

    if success then
        print("✓ [OpenLibrary] Book cover updated successfully!")
        print("  Cover path: " .. cover_path)
        print("  Cover URL: " .. cover_url)
        return true
    else
        print("❌ [OpenLibrary] Failed to update book in database")
        return false, "Database update failed"
    end
end

return OpenLibrary
