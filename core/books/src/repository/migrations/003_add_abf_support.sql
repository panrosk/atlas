-- Add support for ABF (Atlas Book Format)
-- Version: 002
-- Description: Schema changes to support ABF as canonical internal format

-- No schema changes needed - abf_package_path is stored in metadata_json
-- This migration exists to document the format evolution and can be used
-- for future data migrations if needed

-- Future: We might want to add an index on books that have ABF packages
-- For now, this is handled through the JSON metadata
