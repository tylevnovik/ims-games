# 可交互的评分分布图

IMS Games 使用的 `HistogramBin` 和 `histogram` 已[贡献给 GPUI Liquid Glass](https://github.com/tylevnovik/gpui-liquid-glass/commit/bbe0b3e39fa4170e1519f07f08991eacdf99c15e)。客户端和 Direct3D 渲染器在 [Cargo.toml](../Cargo.toml) 中锁定了同一提交，构建时会直接获取组件。

![组件库里的直方图回放](../docs/histogram.png)

## 如何从评分柱查到原始评论

1. [统计逻辑](../src/review.rs) 将有效评分划分为十档。前九档包含下界，不含上界。最后一档包含 90 和 100。没有分数的评论不计入分布。
2. [游戏详情](../src/ui/game.rs) 给每根柱子传入计数、颜色、辅助说明和区间序号。点击后按序号过滤评论，并打开评论列表。图表的分组规则和列表使用相同的函数。
3. [组件实现](https://github.com/tylevnovik/gpui-liquid-glass/blob/bbe0b3e39fa4170e1519f07f08991eacdf99c15e/src/components/histogram.rs) 按传入顺序排列数据。`Some(0)` 是可选的空区间。`None` 表示观测缺失，用横线标记，键盘焦点会跳过。按下后移出再松开会取消选择。

在组件库的 [Playground](https://github.com/tylevnovik/gpui-liquid-glass/blob/bbe0b3e39fa4170e1519f07f08991eacdf99c15e/playground/gallery/community.rs) 中搜索 `Histogram` 或“直方图”，可用模拟的步行时长试用这些交互。库里的[交互回放](https://github.com/tylevnovik/gpui-liquid-glass/blob/bbe0b3e39fa4170e1519f07f08991eacdf99c15e/playground/gallery/replay/controls.rs)覆盖点击、取消、键盘操作和重置。客户端的[原生回放](../src/ui/replay.rs)会检查点击 90 至 100 分区间后，评论行数与图表计数是否一致。
