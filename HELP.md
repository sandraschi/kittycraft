# KittyCraft Help

KittyCraft helps you choose and keep a cat: a breed encyclopedia with kitten and adult portraits,
care, medical and legal guidance, a diary, a sitter calendar, and a chat advisor (Katzi-Berater)
grounded in bundled skills. The in-app guide is in German.

## Get Started

### First steps

1. **Start the window** with `start.bat` (or `.\start.ps1`).
2. **Browse the encyclopedia**: 20 breeds with kitten and adult portraits.
3. **Match breeds** to your home and family.
4. **Check food and plants** with the toxic check before something new comes into the flat.
5. **Keep a diary** and add vet visits and sitter dates to the calendar.

## Functions

- **Breed encyclopedia and matcher.**
- **Toxic check** and a **food calculator**.
- **Animal hospitals and insurance** overview.
- **Diary, calendar and vet visits** in a local database.
- **Chat** (Ctrl+J), the Katzi-Berater, grounded in the bundled skills.

## Usage (GUI, CLI & MCP)

### In the window

F1 opens the Handbuch and Kurzanleitung, Ctrl+K the command palette, Ctrl+J the chat. Ctrl+wheel,
Ctrl+= and Ctrl+- zoom; Ctrl+0 resets.

### CLI

```powershell
kittycraft status
kittycraft breeds
kittycraft skills list
```

### MCP

`kittycraft mcp` serves `kitty_breeds_list`, `kitty_match_breeds`, `kitty_toxic_check`,
`kitty_food_calc`, `kitty_hospitals_and_insurance`, the diary and calendar tools,
`kitty_vet_visit_add` and `kitty_skill_read`.

## Tips & Tricks

- Read the adult portrait, not only the kitten one; the cat lives with you for many years.
- Use the food calculator when you change food or the cat's weight changes.
- Add vaccination and vet dates to the calendar right away.
- Share the sitter calendar with whoever feeds the cat when you are away.
- `kittycraft skills list` shows what the chat knows.

## Common Pitfalls & Safety

- **Not a vet.** The toxic check and the care pages are guidance; call a vet in an emergency.
- **Legal rules and insurance terms change**; confirm with the source.
- **A cloud chat model** receives your questions; a local model keeps them on your machine.
- **Your records and chats** live in the local data folder under `%LOCALAPPDATA%`; back them up.

## Planned Extensions

No roadmap file in this repo (as of 2026-12-13).

## Other Crafts

- **PuppyCraft** is the sibling app for dogs; no data passes between them.
- No other craft exchanges data with KittyCraft (as of 2026-12-13).
