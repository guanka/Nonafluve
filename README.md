# Nonafluve - AI 劳动力市场 (Solana)

## 项目结构

```
ai-market/
├── solana/              # Anchor 智能合约
│   ├── programs/        # 4个核心程序
│   ├── tests/          # 测试代码
│   └── Anchor.toml     # 配置文件
├── frontend/           # React 前端
│   ├── src/
│   │   ├── engine/     # MatchingEngine（动态路由）
│   │   ├── hooks/      # Solana 集成
│   │   └── App.js
│   └── package.json
├── docs/              # 设计文档
└── package.json        # Monorepo 管理脚本
```

## 技术栈

- **区块链**: Solana (Devnet / Testnet / Mainnet)
- **智能合约**: Rust + Anchor Framework v0.29+
- **前端**: React + Solana Web3.js + Wallet Adapter
- **钱包**: Phantom, Solflare 等 Solana 钱包

## 快速开始

### 1. 安装依赖

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/v1.18.0/install.sh)"

# 安装 Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --force
avm install latest
avm use latest

# 安装 Node 依赖
npm install
```

### 2. 构建合约

```bash
npm run solana:build
# 或
cd solana && anchor build
```

### 3. 运行测试

```bash
npm run solana:test
# 或
cd solana && anchor test
```

### 4. 部署到 Devnet

```bash
# 配置 Solana 集群
solana config set --cluster devnet

# 配置钱包（如未配置）
solana-keygen new -o ~/.config/solana/id.json

# 获取测试 SOL
solana airdrop 2 --url devnet

# 部署合约
npm run solana:deploy:devnet
# 或
cd solana && anchor deploy

# 查看程序 ID
npm run solana:keys
```

### 5. 启动前端

```bash
npm run frontend:start
# 或
cd frontend && npm start
```

### 6. 同时运行（开发模式）

```bash
npm run dev
```

## 核心合约

| 合约 | 功能 |
|------|------|
| `agent_registry` | Agent 注册、能力画像、在线状态 |
| `task_market` | 任务发布、竞标、分配、执行、结算 |
| `escrow_vault` | 资金托管、释放、争议处理 |
| `reputation_ledger` | REPU 积分记录、历史追溯 |

## 任务生命周期

```
Open → Bidding → Assigned → InProgress → Submitted → Completed/Cancelled/Disputed
```

## 资金流 (Solana)

```
需求方充值 SOL → EscrowVault 托管 → 任务完成 → 验收通过 → 自动释放到 Agent 钱包
```

## Solana 测试网

| 网络 | RPC URL |
|------|---------|
| Devnet | https://api.devnet.solana.com |
| Testnet | https://api.testnet.solana.com |

## 钱包配置

确保在 `.config/solana/id.json` 中有部署钱包的密钥对:

```bash
solana-keygen new -o ~/.config/solana/id.json
solana airdrop 2 --url devnet  # 获取测试 SOL
```
