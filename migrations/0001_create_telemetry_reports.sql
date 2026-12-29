-- 0001_create_telemetry_reports.sql
-- 基础遥测上报表：按 report_id 幂等去重

CREATE TABLE IF NOT EXISTS telemetry_reports (
    id BIGSERIAL PRIMARY KEY,
    report_id UUID NOT NULL,
    device_id UUID NOT NULL,
    boot_id UUID NOT NULL,
    schema_version TEXT NOT NULL,
    event_timestamp TIMESTAMPTZ NOT NULL,
    kernel_version TEXT NOT NULL,
    os_version TEXT NOT NULL,
    arch TEXT NOT NULL,
    module_name TEXT NOT NULL,
    module_version TEXT NOT NULL,
    payload JSONB NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_telemetry_reports_report_id UNIQUE (report_id)
);

CREATE INDEX IF NOT EXISTS idx_telemetry_reports_device_id ON telemetry_reports (device_id);
CREATE INDEX IF NOT EXISTS idx_telemetry_reports_event_timestamp ON telemetry_reports (event_timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_telemetry_reports_kernel_version ON telemetry_reports (kernel_version);
CREATE INDEX IF NOT EXISTS idx_telemetry_reports_os_version ON telemetry_reports (os_version);
CREATE INDEX IF NOT EXISTS idx_telemetry_reports_module_name ON telemetry_reports (module_name);
CREATE INDEX IF NOT EXISTS idx_telemetry_reports_module_time ON telemetry_reports (module_name, event_timestamp DESC);
