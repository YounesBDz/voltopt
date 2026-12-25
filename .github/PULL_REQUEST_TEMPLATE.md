## Summary

<!-- Describe what this PR changes and why -->

## Checklist

- [ ] Tested on Windows 10/11
- [ ] `cargo clippy -- -D warnings` passes with zero warnings
- [ ] Remains 100% offline with zero telemetry or external CDN calls
- [ ] Any new system tweak is captured in `backup.json` and cleanly reverted by **Undo All**
- [ ] Safe across Intel & AMD CPUs and NVIDIA / AMD / Intel GPUs
