CREATE TABLE IF NOT EXISTS git_host_credentials (
    provider TEXT NOT NULL,
    repository TEXT,
    ciphertext BLOB NOT NULL,
    PRIMARY KEY (provider, repository)
);

DELETE FROM git_host_credentials
WHERE repository IS NULL
  AND rowid NOT IN (
      SELECT MIN(rowid)
      FROM git_host_credentials
      WHERE repository IS NULL
      GROUP BY provider
  );

DELETE FROM git_host_credentials
WHERE repository = ''
  AND EXISTS (
      SELECT 1
      FROM git_host_credentials AS canonical
      WHERE canonical.provider = git_host_credentials.provider
        AND canonical.repository IS NULL
  );

UPDATE git_host_credentials
SET repository = NULL
WHERE repository = '';

DROP INDEX IF EXISTS idx_git_host_credentials_provider_global_unique;

CREATE UNIQUE INDEX idx_git_host_credentials_provider_global_unique
ON git_host_credentials(provider)
WHERE repository IS NULL OR repository = '';
