ALTER TABLE print_outputs
    ADD COLUMN IF NOT EXISTS template_id VARCHAR(100) NULL,
    ADD COLUMN IF NOT EXISTS template_version_no INT NULL;

CREATE INDEX idx_print_outputs_template_ref
    ON print_outputs(template_id, template_version_no, mode);
