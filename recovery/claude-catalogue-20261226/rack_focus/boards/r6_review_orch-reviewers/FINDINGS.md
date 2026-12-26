# Lead · Design R0 re-check: RackFocus board r6 (2026-12-16)
Request: reviewers\requests\20261216-0750_RackFocus_board_r6.md. POSTS.md P2 row present. Findings and yes/no only.

**Verdict: the three r6 changes are yes. One HOLD, now drawn at board stage instead of carried to code: RL13.**

- Stage table (RL15 nit): yes. The pairs light outside-in at 0.90 to 0.98 × shift (go, go, amber, amber, warn), and the red base and the live shift mark appear only with the first amber pair at 0.94. 02 shows one amber pair in both views.
- Hood daylight bar backing: yes. A hard-edged rounded backing is right; it reads as the display's own glass, while a feathered pool would read as a smudge on the bonnet. Keep a clean 1–2 px anti-aliased edge and the 1.5 px cell keylines.
- Cockpit over the passed plate_0: yes. Live parts are vectors over the plate; the vector stand-ins are gone.
- **RL13, the limiter: no, and no longer carried to code.** In 04 all 10 pills strobe red (about 16,880 px, saturated red on the on-phase). My lessons log (2026-12-15): measure RL13 at board R0 and never carry it to code. That was my miss at r5. Fix as the house pattern: on the limiter all 10 pills hold **steady red**; the strobe is a single **≤42 px white-hot jewel** at the centre seam between pills 5 and 6, where outside-in filling ends (on: #FFE8EC with a white core; off: dark). Draw 04L and 04Loff in both views and post the on/off diff (box, red px on the on-phase, white px). The gear cue and HeroGear behaviour stay as in r5 (RL20: one or the other).
