# InkEscrow DoraHacks 提交清单

截止：2026-12-30 04:00 CST；计划 2026-12-29 前提交，提交前需用户点头。

## 已完成
- [x] Soroban 合约：create_bounty / submit / request_changes(max2) / approve_release / refund_expired / unlock 分账
- [x] 合约单测 3 passed（InstaBox，2026-12-17）
- [x] 部署 Stellar testnet，合约 ID `CCLDG4DNLIPY4HODNYA5WBP3JAY5V6HRF26EVYT5W3EMOLSKA5ZKQTLN`
- [x] README 回填合约 ID + 浏览器链接
- [x] 演示页 web/index.html 回填合约 ID，checker 自测通过，页面可打开
- [x] checker 零依赖，node checker/check.test.js 通过

## 还缺
- [ ] 公开 GitHub 仓库（DoraHacks 要求 public repo；本地尚无 git 仓库）— 需用户点头建仓推送
- [ ] 部署交易哈希 / 一次完整流程 tx 记录（create→submit→approve→unlock）写进 README
- [ ] 演示页部署上线给评委链接（或截图+录屏替代）；钱包签名调用未接，页面目前只跑 checker
- [ ] 截图 / 90 秒演示视频（可选加分）
- [ ] DoraHacks Build 表单填写：项目名、一句话、赛道、仓库链接、演示链接、合约 ID
- [ ] x402 HTTP 流程未接（README 已诚实声明）；如时间够可补 402+支付验证
- [ ] 提交前用户点头；奖金钱包/税务资格未确认

## 风险提示
- 未审计，testnet 原型；不花真钱。
- 评委 clone 运行：需保证仓库含 contracts/checker/web/scripts 且 README 命令可跑。
