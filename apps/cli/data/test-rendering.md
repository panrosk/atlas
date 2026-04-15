# Heading Level 1

## Heading Level 2

### Heading Level 3

#### Heading Level 4

##### Heading Level 5

###### Heading Level 6

---

## Paragraphs

This is a simple paragraph with plain text. It should wrap nicely at the terminal width without breaking words mid-way through.

This is a second paragraph separated by a blank line. The reader should show clear spacing between paragraphs.

This paragraph has a very long line that should test word wrapping behavior when the terminal is narrow. Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur.

This paragraph has
a hard line break
using two trailing spaces.

---

## Inline Formatting

This has **bold text** in the middle.

This has *italic text* in the middle.

This has ***bold and italic*** together.

This has `inline code` in the middle.

This has ~~strikethrough~~ text.

Mix of **bold**, *italic*, `code`, and ~~struck~~ in one line.

---

## Blockquotes

> This is a simple blockquote.

> This is a longer blockquote that should also wrap properly when the terminal is narrow. It tests that the quote bar extends correctly across multiple wrapped lines.

> First level quote
> > Nested quote (if supported)

> Multi-paragraph quote part one.
>
> Multi-paragraph quote part two.

---

## Lists

### Unordered Lists

- First item
- Second item
- Third item with a longer description that might wrap to the next line depending on terminal width

- Item with sub-items
  - Sub-item one
  - Sub-item two
    - Deep nested item
  - Sub-item three

* Alternate bullet style
* Another item

### Ordered Lists

1. First ordered item
2. Second ordered item
3. Third ordered item with enough text to potentially wrap around the edge of the terminal viewport

### Mixed Lists

- Unordered parent
  1. Ordered child one
  2. Ordered child two
- Another unordered parent

---

## Code Blocks

### Fenced with Language

```rust
fn main() {
    let greeting = "Hello, world!";
    println!("{}", greeting);

    for i in 0..10 {
        if i % 2 == 0 {
            println!("{} is even", i);
        }
    }
}
```

### Fenced without Language

```
This is a plain code block.
No syntax highlighting expected.
    Indentation should be preserved.
```

### Different Languages

```python
def fibonacci(n):
    if n <= 1:
        return n
    return fibonacci(n - 1) + fibonacci(n - 2)

print([fibonacci(i) for i in range(10)])
```

```javascript
const debounce = (fn, ms) => {
  let timer;
  return (...args) => {
    clearTimeout(timer);
    timer = setTimeout(() => fn(...args), ms);
  };
};
```

```sql
SELECT u.name, COUNT(o.id) AS order_count
FROM users u
LEFT JOIN orders o ON o.user_id = u.id
WHERE u.created_at > '2024-01-01'
GROUP BY u.name
HAVING COUNT(o.id) > 5
ORDER BY order_count DESC;
```

### Long Lines in Code

```
This is a very long line inside a code block that should NOT be wrapped because code blocks typically preserve formatting exactly as-is and let the user scroll horizontally if needed.
```

### Empty Code Block

```
```

---

## Horizontal Rules

Three dashes:

---

Three asterisks:

***

Three underscores:

___

---

## Links and Images

[This is a link](https://example.com) that should render as text.

![Alt text for an image](images/sample.png)

![](images/no-alt.png)

A paragraph with a [link](https://example.com) embedded in it, plus an image below:

![Diagram of architecture](diagrams/arch.png)

---

## Escaped Characters

These should render literally, not as markdown:

\*not italic\*

\*\*not bold\*\*

\# not a heading

\> not a blockquote

\- not a list item

\`not code\`

---

## Edge Cases

### Empty Sections

(nothing here)

### Single Word Paragraph

Hello.

### Very Short Lines

a
b
c

### Paragraph Right After Heading
No blank line between heading and text.

### Multiple Blank Lines




Three blank lines above should collapse to paragraph spacing.

### Unicode and Special Characters

Accented: cafe, resume, naive, cliche

CJK: 这是中文测试 and 日本語テスト

Emoji: Books are great! Reading is fun!

Symbols: arrows and dashes and ellipsis...

Math-like: x squared, n factorial, sum of i

Currencies: $100, 50 euros, 1000 yen

### Very Long Word

Supercalifragilisticexpialidocious and pneumonoultramicroscopicsilicovolcanoconiosis should not break the layout.

### Table (raw markdown)

| Column A | Column B | Column C |
|----------|----------|----------|
| Cell 1   | Cell 2   | Cell 3   |
| Cell 4   | Cell 5   | Cell 6   |

### Nested Formatting in Lists

- **Bold list item**
- *Italic list item*
- `Code list item`
- Item with **bold** and *italic* and `code` mixed

### Code Inside Blockquote

> Here is some quoted text with `inline code` inside it.

### Consecutive Code Blocks

```
Block one
```
```
Block two
```

### Heading with Special Characters

## Section: The "Why" & How (v2.0)

### Deeply Nested Content

- Level 0
  - Level 1
    - Level 2
      - Level 3 with a long description that tests wrapping at deep nesting levels where available width is reduced

---

## Final Section

This is the last section of the test file. If you can see this and scroll arrived here, the pagination and scrolling are working correctly.

The end.
