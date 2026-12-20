# Rattle 上手测试：文案、配图和原始数据

2026 年 12 月，我让 Claude 把 Anthropic 开源的 [Rattle](https://github.com/anthropics/rattle) 从自举编译器开始实际跑了一遍。这里是发在 X 上的那条串背后的材料。

X 上的串：https://x.com/ZxqMain/status/2134312165993779498

## 内容

- `post-short.md`：发出去的 7 条短版
- `post.md`：14 条长版，文末有每个数字的出处和测法
- `1-proof-ratio.png` 到 `6-build-times.png`：六张图
- `bench/`：我写的 Rattle 小程序（`qtest/`）、对照用的 `cat.rs` 和 `cat.c`、原始计时和行数统计

## 读数据前请注意

- 环境是 Apple Silicon Mac 上的 linux/amd64 容器（Rosetta 转译），耗时和比值未必适用于原生 x86 机器。
- 图 3 是 Rattle 官方 README 自报的数字，不是我测的。
- `bench/results-whole-process.json` 里的 zlib 对比被缓冲区重试策略干扰，结论不可用，只作记录保留；有效的解压数据在 `bench/results-zlib-call.json`。
- `bench/qtest/` 参照了 Rattle 仓库（Apache-2.0）`skills/rattle/SKILL.md` 里的范例。
- Rattle 是 Anthropic 发布的研究预览，官方说明不维护、不要用于生产。
