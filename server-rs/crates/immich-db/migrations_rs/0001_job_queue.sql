CREATE TABLE immich_rs.job (
  id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  queue text NOT NULL,
  name text NOT NULL,
  data jsonb NOT NULL DEFAULT '{}'::jsonb,
  state text NOT NULL DEFAULT 'waiting',
  priority integer NOT NULL DEFAULT 0,
  run_at timestamptz NOT NULL DEFAULT now(),
  job_key text,
  dedup_key text,
  created_at timestamptz NOT NULL DEFAULT now(),
  started_at timestamptz,
  finished_at timestamptz,
  error text,
  CONSTRAINT job_state_check CHECK (state IN ('waiting', 'delayed', 'active', 'completed', 'failed'))
);

CREATE UNIQUE INDEX job_queue_job_key_uq ON immich_rs.job (queue, job_key) WHERE job_key IS NOT NULL;

CREATE UNIQUE INDEX job_queue_dedup_key_uq ON immich_rs.job (queue, dedup_key)
  WHERE dedup_key IS NOT NULL AND state IN ('waiting', 'delayed', 'active');

CREATE INDEX job_fetch_idx ON immich_rs.job (queue, priority, run_at, id)
  WHERE state IN ('waiting', 'delayed');

CREATE INDEX job_queue_state_idx ON immich_rs.job (queue, state);

CREATE TABLE immich_rs.queue_state (
  queue text PRIMARY KEY,
  is_paused boolean NOT NULL DEFAULT false,
  updated_at timestamptz NOT NULL DEFAULT now()
);
