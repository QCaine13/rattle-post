# X 帖子草稿：Rattle 上手测试与思考

> 14 条全部基于已跑出的数据。每条都控制在 X 的 280 计数以内（中文字算 2）。
> 想发短一点：只发 1、3、4、8、10、11、14 也成立。
> 所有数字的出处见文末「数据来源」。

---

**1/**
Anthropic 12 月 17 日开源了 Rattle：长得像 Rust、带依赖类型，目标是把程序的正确性一路证明到 x86 可执行文件的字节。

我让 Claude 把仓库拉下来，从自举编译器开始实际跑了一遍。数据和想法见下 👇

**2/**
上手门槛不低：只支持 x86-64 Linux，没有预编译包，编译器得从源码自举，官方说 12 核要 4–6 小时。

我在 Apple Silicon Mac 的 x86-64 容器里跑（Rosetta 转译）。仓库克隆下来 1 GB、5.9 万个文件。

**3/**（配图 1-proof-ratio.png）
每写 1 行 Rattle 代码，要配多少行规约和证明？

216 行的 rounding 示例是 19.4 行，223 行的 queue 是 15.7 行；zlib 是 3.4 行，88 万行的编译器自身是 2.0 行。

各程序证明的性质强弱不同，这个比值不代表难度。

**4/**（配图 2-repo-composition.png）
整个仓库约 1040 万行，配套的证明语言 AnTT 占了 819 万行。

Rattle 源码 110 万行，对应证明 192 万行、规约 31 万行。另有 504 万行是 Lean Mathlib 的 AnTT 译本。

一个证明比代码多的代码库。

**5/**
读文档时印象最深的三点：

· `a + b`、`a[i]` 运行时不查溢出和越界，而是要你证明它不会发生
· 类型默认线性，必须恰好消费一次；想像 Rust 那样丢弃要 `derive(Drop)`
· `unsafe` 块同样要过证明

**6/**（配图 3-official-claims.png）
官方 README 自报的数字整理成了一张卡片。

其中「已验证的 zlib 解压速度约为 libdeflate 的 1.5 倍」我后面复测了；「后端与 LLVM O3 相当」和「光追与工业级相当」官方没给数字，我也没测。

**7/**
Rattle 赌的是：以后代码多由模型写，人只读规约。

50 行的 cat，规约 51 行，证明 301 行。人审那 51 行，证明交给机器查。

但官方也把「规约对不懂 AnTT 的人是否可读」列为未解问题，且源码到 MIR 这步是被信任而非证明的。

**8/**（配图 6-build-times.png）
实测。自举跑了 2 小时 44 分，最后两次 O3 构建逐字节一致。

之后比想象中快：首次带证明构建 cat 197 秒（含标准库检查）；改一行注释再重建 4.4 秒；不查证明的构建 0.46 秒。

**9/**
让 Claude 照着仓库 skill 里的范例，自己写了 3 个带契约的函数：clamp、不溢出的 midpoint、数组计数。

前两个零手写证明直接过。计数那个第一次被拦：`count += 1` 得证明不溢出。补强一条循环不变式，第 2 次通过。

**10/**
反过来测：故意改错，看它拦不拦。

· `<` 改成 `<=`：循环不变式不成立，拒绝
· clamp 少写一个分支：`result ≤ hi` 证不出，拒绝
· midpoint 写成 `(a + b) / 2`：要证 `a + b < 2^32`，拒绝

最后一个就是经典的二分查找溢出 bug。

**11/**（配图 4-zlib-decompress.png）
性能：用仓库自带的基准驱动，只计一次解压调用，对比 Debian 自带的 libdeflate 和 zlib。

三份数据上，已验证的 Rattle zlib 是 libdeflate 的 1.50–1.56 倍（预热后）、1.24–1.48 倍（冷启动），是 zlib 的 3.5–4.8 倍。

**12/**
这和官方的「约 1.5 倍」对上了，但别过度解读：

我的 libdeflate 是发行版的普通构建，官方用的是带 PGO 的；数据是我自己凑的三份；环境是 Rosetta 转译，不是原生 x86。只能说在我这里方向一致。

**13/**（配图 5-binary-size.png）
彩蛋：同一个 cat，带证明的 Rattle 二进制 62–78 KB，不依赖 libc。

Rust 默认 std 构建是 331 KB（动态）/ 425 KB（musl 静态），没做体积优化。动态链接 glibc 的 C 最小，14 KB。

**14/**
小结：Rattle 是研究预览，官方明说不维护、别用于生产。它更像一份存在性证明：全程可证明的系统语言能做到什么程度。

门槛很高，但编译器到手后，写带契约的小函数比我预想的顺。真正的难题还是规约怎么让人读懂。

---

## 数据来源

- 图 1、图 2：对 `github.com/anthropics/rattle` 初始提交 `3237c1496` 用脚本统计，只计 git 跟踪的普通文件（1,281 个符号链接不计），去掉空行和整行注释。`proofs/` 与 `lemmas/` 目录计为证明，`specs/` 计为规约。目录级统计包含该目录下的测试代码。原始计数在 `bench/repo-line-counts.json`。
- 图 3 及第 2、6 条里的官方数字：仓库的 `README.md` 与 `rattle/README.md`。
- 第 7 条 cat 的行数：`rattle/tests/programs/cat` 下 `src/main.rt`、`specs/Lib.antt`、`proofs/*.antt` 的原始行数（`wc -l`）。图 1 里的 cat 还包含同目录的 vectored 变体，所以是 110 行。
- 第 8 条：自举 9,826 秒（2 小时 43 分 46 秒）；cat 首次构建 197 秒；改一行注释后重建 3 次为 5.7 / 4.4 / 3.8 秒，取中位数（什么都不改空跑 bazel 约 0.6–1.3 秒）；`--unproved` 构建 3 次为 0.48 / 0.45 / 0.46 秒，它不经过 bazel。zlib 示例带证明构建 56 秒（标准库已构建过）。
- 第 9、10 条：程序在 `bench/qtest/`，31 行代码、17 行规约、42 行证明文件（大部分是导入样板）。写法参照了仓库 `skills/rattle/SKILL.md` 里的 sift 范例。
- 第 11 条：Rattle 侧是仓库的 `examples/zlib/benchmark/drivers/rattle`（`faster` 变体，O3，带证明）；C 侧是同目录的 `main.c` 加 `libdeflate.c` / `zlib.c`，用 gcc 14.2 `-O3` 链接 Debian 的 libdeflate 1.23 与 zlib 1.3.1。驱动只对解压调用计时。语料是仓库里的 .rt 源码拼接（41 MB）、.antt 证明拼接（24 MB）、自举出的 `rattle` 可执行文件前 60 MB，均用 zlib level 6 压缩，输出逐字节校验。每个组合 9 次取中位数，原始计时在 `bench/results-zlib-call.json`。`assembly` 变体需要 AVX-512，这个环境没有。
- 第 13 条：`bench/cat.rs`、`bench/cat.c`。Rust 1.100.1、gcc 14.2.0，Rust 与 C 的二进制已 strip，Rattle 的没有。1.1 GB 数据过 cat 的吞吐在同一量级（Rattle 约 7.4 GB/s，Rust 6.0–6.5 GB/s，C 9.3 GB/s），主要受系统调用限制，所以没有画图；原始计时在 `bench/results-whole-process.json`。
- 运行环境：Apple M5 Pro，Apple `container` 1.8.0 的 linux/amd64 容器（Rosetta 转译，`/proc/cpuinfo` 显示 VirtualApple），16 核 / 32 GB。耗时和比值都未必适用于原生 x86 机器。

## 发之前请注意

- Rattle 是 Anthropic 发布的。仓库里没有任何地方说它是 Claude 设计或编写的，所以文案里没有写「Claude 发明的语言」。
- Claude 的训练数据早于 Rattle 发布，这次是它第一次接触这门语言，以上是它读文档、读源码并实际跑了一遍之后的初步印象。
- `bench/results-whole-process.json` 里还有一组「整个进程解压」的计时，那组对比被缓冲区重试策略干扰，结论不可用，没有进入文案和图。
