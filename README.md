# Vigil

> If it goes quiet, you'll know.

**Vigil** is a self-hostable, multi-tenant monitoring service designed to ensure your silent background infrastructure is actually running. Instead of alerting you when something breaks, Vigil alerts you when something *stops talking*. 

### Features
* **Lightning-Fast Ping API:** Driven by Axum for ultra-low latency check-ins.
* **Granular Schedules:** Native Loco task tracking to scan for dead monitors every minute.
* **Queued Alerting:** Background workers handle notification dispatching smoothly via asynchronous queues.
* **Built-in Auth:** Complete user management and dashboard API routing.
