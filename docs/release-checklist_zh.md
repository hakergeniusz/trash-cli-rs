# 发布检查清单

## 发布前

1. 更新 `blood/package.blood` 和 CLI 输出的版本号。
2. 运行 `just release-check`。
3. 检查 `README.md`、选项兼容性、临时目录行为和平台差异文档。
4. 确认发布说明注明 Linux x86-64、arm64 和 `gio` 运行时依赖。
5. 确认分支检查通过后再推送版本 tag。

## 验收标准

- `blood check` 通过。
- `blood test` 通过。
- `blood lint` 没有发现。
- `blood build` 能生成 `trash` 可执行文件。
- 可执行文件的 `--version` 与 `blood/package.blood` 一致。
- Linux x86-64 和 arm64 原生 CI 能构建并测试程序。
- GitHub Release 附带两种 Linux 架构的压缩包。

此版本不包含 Cargo 或 crates.io 发布步骤。Windows 和 macOS 目前不是
Blood 版本的发布目标。
