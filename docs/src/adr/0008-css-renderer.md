# 0008 Our own drawing of HTML and CSS, to grade the exercises

- Status: Accepted
- Date: 2027-01-02

## Context
In the HTML and CSS tool, students copy drawings, in the spirit of CSSBattle. The score is the
likeness of two pictures, and our rule is that the browser's score is never trusted. So the
server must draw the student's page itself. The server is small (2 cores, 4 GB, shared with
staging and dev), and a student may send anything, including code made to block it.

Options considered:

- **A headless Chromium on the server**: exact, but several hundred MB of memory, seconds per
  drawing for a class that submits together, and a very large program to keep up to date while
  it runs code written by strangers.
- **Trust the browser**: simple, but any student could send a perfect score; and a page cannot
  read back the pixels of an `<iframe>` anyway.
- **A small renderer in Rust**, limited to what drawings need.

## Decision
`jt-css-engine` reads HTML and CSS, applies the cascade, and draws the page as a picture of
400 × 300 pixels. Places and sizes (blocks, flex, grid, positions) come from
[taffy](https://github.com/DioxusLabs/taffy) (MIT), the layout library of several Rust user
interfaces. Everything else is ours.

The same code runs in the browser (live score) and on the server (recorded score). What the
student sees as "your result" is the real browser, in an `<iframe>` where nothing can run or
load.

Not drawn: text, images, filters, blending, animations, 3D, `float`, tables. The tool says so
when a student uses one of them.

## Consequences
- The score is immediate, costs the server a few hundredths of a second, and cannot be forged.
- Every limit is ours: size of the code, number of elements, depth, work of the drawing.
- Our drawing may differ from the browser's. An example program compares the two on all
  battles, exercises and a set of tricky pages; remaining differences are softer edges. It must
  be run again when the renderer or taffy changes.
- A new CSS feature must be written before a lesson can grade it.
