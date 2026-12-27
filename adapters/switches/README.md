# 交换机适配器

- `generic_switch.GenericSwitchAdapter`（`generic-switch`）：通用识别 + 只读巡检计划；
- 端口/VLAN 等写操作需要先在 `adapters/switches/profiles/` 增加厂商画像并实现 `_execute()`；
- 连接方式：SSH（Netmiko，`device_type` 可配）或 SNMP。
