# genieacs — ForgePilot 集成

- 上游仓库：https://github.com/genieacs/genieacs
- 许可证：AGPL-3.0
- 层：networking ｜ 接入方式：http-api ｜ 成熟度：stable
- 能力：tr069, cwmp, acs, ont-management

## 说明

光猫集中管理唯一成熟开源路线：TR-069/CWMP ACS，通过 NBI REST API 只读优先调用（独立部署，不修改其代码）。

## 连接到

- `workflows/configuration/device-config.workflow.yaml`
- `workflows/maintenance/ops-maintenance.workflow.yaml`

## 清单文件

见同目录 `integration.yaml`（schema：`integrations/_schema/integration.schema.json`）。
