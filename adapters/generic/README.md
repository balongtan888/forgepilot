# 通用设备适配器

`generic_device.GenericDeviceAdapter`（`generic-device`）用于没有专属画像的设备：
基于 nmap / SNMP sysDescr / HTTP 标题 / MAC OUI 等**可观测证据**做识别与只读状态巡检。

> 扫描只能针对已授权的网段（见 `docs/policies/safety-and-legal.md`）。
