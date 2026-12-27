# SkylineR34Mfd · the 44 sign-off findings of issue #105, answered

Draft for `HANDOVER.md`, 2026-12-22. It stands here on purpose: a `HANDOVER.md` in the dash's folder makes the OSD list the dash as shipped (`crates/fh6-clusters/build.rs`) and asks for the panel (`review_panel_gate`). Move it there when the dash is finished.

- **Board**: answered by board v4.2, if R0 passes it. The code must then match the board.
- **Plates**: comes with the new renders.
- **Code**: open, to be done with the code for v4.2.
- **Done**: nothing left to do.

| # | Answered by | How |
|---|---|---|
| F1 | Done | In the code since 2026-12-22 (`model::TorqueLoad`): the load is a share of the most torque this car has given at full throttle, and before that the pedal tells it. The row has no red zone unless the driver sets one. Tests `torque_load_is_a_share_of_what_the_car_can_give`, `the_torque_row_is_never_red_unless_the_driver_sets_a_mark`. |
| F2 | Board | The gear stands in the cut of the oil dial with its roof raised to 0.275 R; cap 108 px, nothing clipped in any state. |
| F3 | Board | The G pod and the mini dial are gone. The display's figures measure 4.7:1 or more in all 12 checked states (`check\pre-check-output.txt`). The code must repeat the measurement. |
| F4 | Board | Figures have a cap of 28 px, the G value 23, the PEAK value 18 (it was 15 until 2026-12-22 20:51 UTC). Captions of 8 to 14 px are print, not live. |
| F5 | Board | The bars were still brighter than the rev counter's print until 2026-12-22 20:51 UTC (0.35 against 0.16 in the glance view); now both are 0.16 (`check\rank.txt`). |
| F6 | Board | The G ring is grey and turns red past 1 g only. The red dashes on the graph and the red lines on the bars stay, dimmed: they are the marks the driver sets, as on the car's RED ZONE page. |
| F7 | Board | The brand stands in the lamp bay between the dials, where no needle passes. The needle still crosses "x1000r/min", as on the car. |
| F8 | Board | No pictograms in the rows; throttle is a whole number. |
| F9 | Board | The mini dial is gone. The speedometer is the car's second big dial; the digits in its window are ours, because the speed ranks second. |
| F10 | Board | The G value stands in the screen's corner, clear of the ring. |
| F11 | Board | The numerals are white and only the ticks from the shift point to the limiter are red. At the limiter the needle lies on the white limiter mark. |
| F12 | Board | "10" stands clear of the gear's cut. |
| F13 | Code | Decide between fixed digit cells and centred text in the speed window: the number must not jump sideways when a digit changes. |
| F14 | Board | Computed from the flat colours: dark on the pale cell 7:1, the normal caption 6.6:1. |
| F15 | Board | The pictogram is gone. |
| F16 | Board | The print is asked at 0.45 instead of 0.17 (R0, question 3). |
| F17 | Code, half done | Since `9d245f92` the dash declares its 30 seconds of history, so the review pictures drive them first. To be seen on a render, with the peak above the live value. The board shows it (`page_history`). |
| F18 | Board | The triangle was missing until 2026-12-22 20:55 UTC; now 18 px high beside the figure. That only the bar's end turns red is logged in `RESEARCH.md` 21. |
| F19 | Board | 0, 4, 10, 20 and 40 of the car's 12 labels; logged in `RESEARCH.md` 20. The ring is dimmed to 0.06. |
| F20 | Code | The review pictures of a road car set no drivetrain, which reads as front-wheel drive, so F-TORQUE is never seen there. Needs a picture of our own with all-wheel drive. The page shows on all-wheel drive only. |
| F21 | Board | Two dials of one size on one panel and the display in its housing, placed as measured on the photo (`check\photo_tach.png`). |
| F22 | Board | One panel and one housing instead of seven loose boxes. |
| F23 | Plates | The depth comes from the plates; the film bar asks for it first. |
| F24 | Board, plates | The lamp row is gone. The REV. LED is steady red from the shift on; only the white limiter mark strobes. The LED's lens is a plate. |
| F25 | Board, code | One soft streak over panel and dials, none over live data. The kit draws it, moved by `VirtualLight`. |
| F26 | Board | The car's dials have no ring (`stock_cluster_straight_on_lit_qest.jpg`), so the chrome is gone. |
| F27 | Board, code | The needle's tail ends 0.23 R behind the centre, the cut begins at 0.275 R. The code must cut the glow off at the cut. |
| F28 | Code | Shadow under the needle, away from the light; it must be seen beside the glow. |
| F29 | Code | The screen's gradient needs a dither, or the prebuilt `lcd_backlight_mura`. **Settled in the recipe 2026-12-23:** the ground is a plate of its own (`screen_ground`), dithered, with what the glass mirrors; a test proves that it has no bands. It is drawn when the plates have passed. |
| F30 | Plates | The seam was the tile border of `pod_plastic_v3`; the housing is rendered without that texture. |
| F31 | Plates | Smoked red lens, `mat::led_cap([0.09, 0.006, 0.008], 0.0)`. |
| F32 | Plates | No floating dial any more. The shade in each hole comes from the plates' light angles. |
| F33 | Board, plates | One black glass screen in the car's housing. Hues left: green, white, red, the teal PEAK box and the salmon needle, all from the real display, and an amber G dot. |
| F34 | Code | The new gear stands whole on its own frame and the old one is gone; today both fade over 80 ms. |
| F35 | Board | The dark phase differs from the build-up: the gear's rim is red, not amber, also without colour (`check\cvd_pair.png`). |
| F36 | Code | The lamp row is gone; the REV. LED needs the same care when it lets go after an upshift. |
| F37 | Done | In the code since 2026-12-22 (`model::RevNeedle`): no lead for 0.15 s after a gear change, never past the engine. Test `the_needle_never_moves_past_the_engine`. |
| F38 | Done | In the code since 2026-12-22: the needle rests on the limiter (`the_needle_rests_on_the_limiter_and_lets_go_on_the_upshift`), and every figure of the display changes at most five times a second (`a_figure_changes_at_most_five_times_a_second`). |
| F39 | Board, scrim | Everything stays inside 1440 x 560, on a case of its own. The scrim needs both outlines (`RESEARCH.md` 22). |
| F40 | Board, code | All four faces are drawn (`preset_*`). They must be rendered from the code too, and the handover written. |
| F41 | Done | `RESEARCH.md` 20 to 22 say what the dash reads and what was dropped; the status line in `README.md` is right since 2026-12-22. |
| F42 | Done | `RESEARCH.md` 20: the handbrake rule comes from an aftermarket controller, and the model does not use it. |
| F43 | Code, plates | The old sprites go with the code for v4.2; list `tach_ring_440` as unused for the coordinator. The mura: see F29. **Listed 2026-12-23:** `review\unused_assets_2026-12-23.md`, 67 files, the code loads none; nothing deleted, that is for the coordinator and TJX. |
| F44 | Plates | Write each master with its folder's name when the new plates enter the dash's `ASSETS.md`. |
