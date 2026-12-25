# Gaming Guide by GPU, VRAM & Laptop Thermals

VoltOpt automatically customizes these recommendations inside its **Gaming Guide** tab based on your detected hardware.

## NVIDIA Laptop GPUs (RTX / GTX)
- **Low Latency Mode:** `On` globally (in-game **NVIDIA Reflex: On + Boost** overrides this automatically).
- **Power Management Mode:** `Normal` globally (keeps desktop idle cool) → set `Prefer Maximum Performance` per-game under **Program Settings**.
- **Shader Cache Size:** `10 GB` or `Unlimited` (eliminates Unreal Engine 5 / DX12 shader stutters).
- **Texture Filtering — Quality:** `High Performance` | **Trilinear Optimization:** `On`.

## AMD Radeon Laptop GPUs
- **Radeon Anti-Lag / Anti-Lag 2:** `Enabled` for competitive shooters.
- **Radeon Chill & Radeon Boost:** `Disabled` for steady frame pacing.
- **Texture Filtering Quality:** `Performance` | **Surface Format Optimization:** `Enabled`.

## Intel Arc / Iris Xe Laptop GPUs
- Keep Intel Graphics drivers updated (frequent DX11/DX12 FPS gains).
- Enable **Low Latency Mode** and use **Intel XeSS** or **FSR Quality** upscaling.

## Texture Quality by VRAM Tier
- **4 GB VRAM:** `Low–Medium`
- **6 GB VRAM:** `Medium` (keeps VRAM safely below 5.5 GB to stop sudden 1% low drops)
- **8 GB VRAM:** `High`
- **12+ GB VRAM:** `High–Ultra`

## Laptop Cooling Checklist
- Always game plugged into **AC power**.
- Elevate the rear of the laptop **2–3 cm** (typically drops CPU & NVMe SSD temps by `6–10°C`).
- Cap in-game FPS at your display refresh rate (or `Hz - 3` when using G-SYNC/FreeSync VRR) so the GPU stays below 99% load and avoids input latency spikes.
