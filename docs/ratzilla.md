# Browser evaluation record

Checkpoint 6790cce evaluated sharing the approved Ratatui tavern and board. The owner chose the full shared implementation in [ADR 008](decisions/008-unified-client.md). The exploratory source and its original measurements remain recoverable from that commit. The current [review procedure](testing/checks.md) exercises the regular clients.

The comparison showed that Ratatui selection, tables, colors, wrapping and game navigation could run in the browser. The [Canvas backend](https://docs.rs/ratzilla/0.3.1/src/ratzilla/backend/canvas.rs.html) gave predictable coordinates for compact layouts. A canvas alone lacked semantic navigation and ordinary browser text editing. Browser zoom and high-density displays exposed the difference between layout dimensions and the backing bitmap. The production adapter addresses those findings with native inputs, an accessible transcript, positioned controls and density-aware canvas resizing.

The evaluation covered a limited part of gameplay. Its timings and reuse measurements describe that revision only. Use the live comparison gallery to assess the full client.
