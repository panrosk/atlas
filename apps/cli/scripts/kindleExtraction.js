var bookElements = [];
var scrapedBooks = [];
var processedCount = 0;
var totalHighlights = 0;
var startTime = Date.now();

function extractHighlightsRustStyle(annotationSection) {
  if (!annotationSection) {
    return [];
  }

  var highlights = [];
  var highlightElements = annotationSection.querySelectorAll('.kp-notebook-highlight span#highlight');

  for (var i = 0; i < highlightElements.length; i++) {
    var element = highlightElements[i];
    var text = element.textContent.trim();

    if (text && text.length > 0) {
      var highlight = {
        id: 'highlight_' + i,
        type: 'highlight',
        text: text,
        extractedAt: new Date().toISOString()
      };
      highlights.push(highlight);
    }
  }

  return highlights;
}

function extractBookMetadataRustStyle(annotationSection) {
  if (!annotationSection) {
    return { title: "Unknown Title", author: "Unknown Author" };
  }
  var titleElement = annotationSection.querySelector('h3.kp-notebook-metadata');
  var authorElement = annotationSection.querySelector('p.kp-notebook-metadata.a-spacing-none');
  var title = titleElement ? titleElement.textContent.trim() : "Unknown Title";
  var author = authorElement ? authorElement.textContent.trim() : "Unknown Author";
  return { title: title, author: author };
}

// Minimal loading UI for speed
function injectFastUI() {
  var loadingHTML = `
    <div class='fast-scraper'>
      <div class='fast-dialog'>
        <h3>⚡ MindShelf Fast Scraper</h3>
        <div class='fast-stats'>
          <span id='book-progress'>0/0</span> books •
          <span id='highlight-count'>0</span> highlights •
          <span id='time-count'>0s</span>
        </div>
        <div class='fast-current' id='current-book'>Starting...</div>
      </div>
    </div>`;
  document.body.insertAdjacentHTML('beforeend', loadingHTML);
  var style = document.createElement('style');
  style.textContent = `
    .fast-scraper{position:fixed;top:20px;right:20px;z-index:9999;font-family:system-ui;pointer-events:none}
    .fast-dialog{background:rgba(0,0,0,0.9);color:#fff;padding:15px 20px;border-radius:8px;font-size:14px;min-width:300px;box-shadow:0 4px 12px rgba(0,0,0,0.3)}
    .fast-dialog h3{margin:0 0 10px 0;font-size:16px}
    .fast-stats{color:#4CAF50;font-weight:bold;margin-bottom:8px}
    .fast-current{color:#2196F3;font-style:italic;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}`;
  document.head.appendChild(style);
}

function updateFastUI(processed, total, bookTitle, highlightCount, timeElapsed) {
  document.getElementById('book-progress').textContent = processed + '/' + total;
  document.getElementById('highlight-count').textContent = highlightCount;
  document.getElementById('time-count').textContent = timeElapsed + 's';
  document.getElementById('current-book').textContent = bookTitle || 'Processing...';
}

function removeFastUI() {
  var ui = document.querySelector('.fast-scraper');
  if (ui) ui.remove();
}

// Ultra-fast annotation detection
function waitForAnnotationFast(callback) {
  var started = Date.now();
  var timeout = 800;
  var interval = 20;

  function check() {
    var section = document.getElementById('annotation-section');
    if (section && section.innerHTML.trim()) {
      callback(section);
      return;
    }
    if (Date.now() - started >= timeout) {
      callback(null);
      return;
    }
    setTimeout(check, interval);
  }
  check();
}

function fastClick(element) {
  element.dispatchEvent(new MouseEvent('click', { view: window, bubbles: true, cancelable: true }));
}

function processInParallel() {
  var batchSize = 5;
  var batches = [];
  for (var i = 0; i < bookElements.length; i += batchSize) {
    batches.push(bookElements.slice(i, i + batchSize));
  }

  var batchIndex = 0;
  function processBatch() {
    if (batchIndex >= batches.length) { finalizeFast(); return; }
    var currentBatch = batches[batchIndex];
    var completedInBatch = 0;

    for (var i = 0; i < currentBatch.length; i++) {
      (function(element, index) {
        var container = element.closest('.kp-notebook-library-each-book');
        var titleEl = container ? container.querySelector('h2.a-text-bold') : null;
        var bookTitle = titleEl ? titleEl.textContent.trim() : 'Book ' + (index + 1);

        fastClick(element);
        setTimeout(function() {
          waitForAnnotationFast(function(annotationSection) {
            var bookMetadata = extractBookMetadataRustStyle(annotationSection);
            var highlights = extractHighlightsRustStyle(annotationSection);
            var bookData = {
              title: bookMetadata.title !== "Unknown Title" ? bookMetadata.title : bookTitle,
              author: bookMetadata.author,
              highlights: highlights,
              annotationsHtml: annotationSection ? annotationSection.innerHTML : '',
              bookIndex: index + 1
            };
            scrapedBooks.push(bookData);
            processedCount++;
            totalHighlights += highlights.length;

            var timeElapsed = Math.round((Date.now() - startTime) / 1000);
            updateFastUI(processedCount, bookElements.length, bookTitle, totalHighlights, timeElapsed);

            completedInBatch++;
            if (completedInBatch === currentBatch.length) {
              batchIndex++;
              setTimeout(processBatch, 50);
            }
          });
        }, i * 50);
      })(currentBatch[i], batchIndex * batchSize + i);
    }
  }
  processBatch();
}

function processSequentialFast() {
  var currentIndex = 0;
  function processNext() {
    if (currentIndex >= bookElements.length) { finalizeFast(); return; }

    var bookElement = bookElements[currentIndex];
    var container = bookElement.closest('.kp-notebook-library-each-book');
    var titleEl = container ? container.querySelector('h2.a-text-bold') : null;
    var bookTitle = titleEl ? titleEl.textContent.trim() : 'Book ' + (currentIndex + 1);

    var timeElapsed = Math.round((Date.now() - startTime) / 1000);
    updateFastUI(currentIndex + 1, bookElements.length, bookTitle, totalHighlights, timeElapsed);

    fastClick(bookElement);
    waitForAnnotationFast(function(annotationSection) {
      var bookMetadata = extractBookMetadataRustStyle(annotationSection);
      var highlights = extractHighlightsRustStyle(annotationSection);
      var bookData = {
        title: bookMetadata.title !== "Unknown Title" ? bookMetadata.title : bookTitle,
        author: bookMetadata.author,
        highlights: highlights,
        annotationsHtml: annotationSection ? annotationSection.innerHTML : '',
        bookIndex: currentIndex + 1
      };
      scrapedBooks.push(bookData);
      totalHighlights += highlights.length;

      currentIndex++;
      setTimeout(processNext, 30);
    });
  }
  processNext();
}

function finalizeFast() {
  var timeElapsed = Math.round((Date.now() - startTime) / 1000);
  scrapedBooks.sort(function(a, b) { return a.bookIndex - b.bookIndex; });

  setTimeout(function() {
    removeFastUI();

    // Convert scraped books to the format expected by Rust
    var highlightsArray = [];
    for (var i = 0; i < scrapedBooks.length; i++) {
      var book = scrapedBooks[i];
      for (var j = 0; j < book.highlights.length; j++) {
        var highlight = book.highlights[j];
        highlightsArray.push({
          content: highlight.text,
          datasource: {
            type: "Book",
            title: book.title,
            author: book.author,
            cover: null
          }
        });
      }
    }

    var finalResult = {
      success: true,
      totalBooks: scrapedBooks.length,
      totalHighlights: totalHighlights,
      books: scrapedBooks,
      processingTimeSeconds: timeElapsed,
      averageTimePerBook: scrapedBooks.length ? Math.round((timeElapsed / scrapedBooks.length) * 100) / 100 : 0,
      extractionMethod: "rust-style-selectors",
      completedAt: new Date().toISOString()
    };

    // Store result in window for Rust to retrieve
    window.SCRAPING_RESULT = highlightsArray;
    window.SCRAPING_COMPLETE = true;

    // Navigate back to localhost using Tauri internals
    setTimeout(function() {
      if (window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke) {
        window.__TAURI_INTERNALS__.invoke('plugin:event|emit', {
          event: 'go-to-localhost',
          payload: {}
        });
      }
    }, 3000);
  }, 1000);
}

function loadAllBooksWithScrolling(callback) {
  var previousCount = 0, currentCount = 0, stableCount = 0;
  var maxScrollAttempts = 50, scrollAttempts = 0;

  function scrollAndCheck() {
    var currentBooks = document.querySelectorAll('div.a-row.kp-notebook-library-each-book a');
    currentCount = currentBooks.length;

    if (currentCount === previousCount) { stableCount++; }
    else { stableCount = 0; }
    previousCount = currentCount; scrollAttempts++;

    if (stableCount >= 3 || scrollAttempts >= maxScrollAttempts) {
      callback(currentCount);
      return;
    }

    window.scrollTo(0, document.body.scrollHeight);
    setTimeout(scrollAndCheck, 2000);
  }
  scrollAndCheck();
}

function startRustStyleScraping() {
  var initialNodeList = document.querySelectorAll('div.a-row.kp-notebook-library-each-book a');

  if (initialNodeList.length >= 25) {
    loadAllBooksWithScrolling(function(finalCount) {
      var finalNodeList = document.querySelectorAll('div.a-row.kp-notebook-library-each-book a');
      bookElements = Array.prototype.slice.call(finalNodeList);
      startProcessingAllBooks();
    });
  } else {
    bookElements = Array.prototype.slice.call(initialNodeList);
    startProcessingAllBooks();
  }
}

function startProcessingAllBooks() {
  if (bookElements.length === 0) {
    return;
  }

  injectFastUI();
  updateFastUI(0, bookElements.length, 'Initializing...', 0, 0);
  startTime = Date.now();
  window.scrollTo(0, 0);

  setTimeout(function() {
    if (bookElements.length >= 8) {
      processInParallel();
    } else {
      processSequentialFast();
    }
  }, 1000);
}

function main() {
  setTimeout(startRustStyleScraping, 500);
  return [];
}

return main();
