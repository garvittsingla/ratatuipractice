# Ratatui Practice — Simple Todo List TUI
Here is the demo (displayed if `demo.gif` exists at the repository root):

![Demo of the app](./demo.gif)


This repository contains a minimal example TUI (terminal user interface) application built using Ratatui. The goal is to demonstrate the core application logic patterns used in Ratatui-based apps: terminal lifecycle, event loop, rendering pipeline, and state management.

## Overview

The app is a small todo list viewer. It demonstrates:

- Terminal initialization and restoration (setup/teardown)
- Main event loop (draw -> input -> update)
- Separation of concerns: `run()` (loop) vs `render()` (drawing)
- Stateful widgets: using a `ListState` to track selection
- How to layout widgets with `Layout` and `Constraint`

Files of interest:

- `src/main.rs` — application entry point and logic

## How it works (app logic)

1. Terminal lifecycle

   - The program installs `color_eyre` for improved error messages.
   - `ratatui::init()` puts the terminal into the mode required for drawing (raw mode, alternate screen, etc.).
   - `ratatui::restore()` is called before exiting to restore the terminal to its original state. This is critical; otherwise, the terminal can remain in raw mode and behave oddly.

2. Application state

   - `AppState` holds the application state: the list of `TodoItem`s and a `ListState` to track which item is selected.
   - `TodoItem` is a simple struct with `description` and `is_done` fields. The example app doesn't yet fully use `is_done`, but it's there to show how status could be tracked.

3. The main loop (`run`)

   - The `run` function receives ownership of the terminal and a mutable reference to `AppState`.
   - It loops forever until an exit key is pressed (Escape in this example).
   - Each iteration:
     - Calls `terminal.draw(|f| render(f, appstate))?;` to redraw the UI. The closure receives a `Frame` that the `render` function uses to draw widgets.
     - Calls `event::read()` to wait for user input.
     - Matches on key presses to update `AppState` (for example, `j` to move selection down, `k` up).

4. Rendering (`render`)

   - `render` receives the `Frame` and a mutable reference to `AppState`.
   - It uses `Layout` to split the terminal area into regions: a bordered outer block and an inner area for the list.
   - A `Block` widget draws the border and title.
   - A `List` widget is created from `AppState.items` and drawn with `frame.render_stateful_widget(list, inner_area, &mut appstate.liststate);` so the widget can show which item is selected.

## Interaction

- j: move selection down
- k: move selection up
- Esc: exit

(The example uses `crossterm` event reading via `ratatui`.)

## Extending the app

Ideas to expand this example:

- Toggle `is_done` with the spacebar and visually mark completed items
- Add item creation and deletion (an input mode to type new items)
- Persist items to a file between runs
- Add colors and styles per item (e.g., completed items in dimmed text)

## Troubleshooting

- Nothing renders / blank screen:
  - Ensure `render` actually calls `frame.render_widget` or `frame.render_stateful_widget` for widgets. If a widget is constructed but not rendered, nothing will appear.
  - Ensure the `terminal.draw()` closure calls your `render` function correctly (match the closure signature).

- Application exits immediately:
  - Make sure your event loop waits for input using `event::read()` and doesn't break out early.

- Terminal is left in raw mode after panic:
  - Run the app inside a debugger/RAII guard that restores the terminal in a `Drop` implementation, or ensure `ratatui::restore()` is called in a `catch_unwind`/`panic` handler.

## Run locally

Build and run the app with:

```bash
cargo run
```

## Notes

This example is intentionally minimal to focus on architecture over features. The key takeaway is the `draw -> read event -> update -> repeat` cycle and using `Frame`/widgets to separate rendering from logic.
