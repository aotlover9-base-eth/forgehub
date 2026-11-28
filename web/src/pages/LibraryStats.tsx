import { Card, Skeleton } from '../design';
import { useMyStats } from '../api/hooks';
import { fmt, m } from '../i18n/messages';

/** Humanize a millisecond duration the way `fg stats` does. */
function humanMs(ms: number): string {
  if (ms < 1000) return fmt(m.libraryStats.unitMs, { value: ms });
  const secs = ms / 1000;
  if (secs < 60) return fmt(m.libraryStats.unitSeconds, { value: secs.toFixed(1) });
  const mins = secs / 60;
  if (mins < 60) return fmt(m.libraryStats.unitMinutes, { value: mins.toFixed(1) });
  const hours = mins / 60;
  if (hours < 48) return fmt(m.libraryStats.unitHours, { value: hours.toFixed(1) });
  return fmt(m.libraryStats.unitDays, { value: (hours / 24).toFixed(1) });
}

/**
 * "Your library" run summary (Obsidian stat grid).
 */
export default function LibraryStats() {
  const stats = useMyStats();
  if (stats.isPending) {
    return (
      <Card variant="outlined">
        <Skeleton lines={2} />
      </Card>
    );
  }
  if (stats.isError || !stats.data) {
    return null;
  }
  const data = stats.data;
  return (
    <Card variant="outlined">
      <div style={{ display: 'grid', gap: 'var(--fh-space-3)' }}>
        <div className="fh-card-head" style={{ marginBottom: 0 }}>
          <h2 className="fh-card-head__title">{m.libraryStats.title}</h2>
        </div>
        {data.runs === 0 ? (
          <p style={{ margin: 0, color: 'var(--fh-text-2)' }}>
            {m.libraryStats.emptyBefore} <code>fg stats</code> {m.libraryStats.emptyAfter}
          </p>
        ) : (
          <>
            <div className="fh-stats-strip" style={{ marginBottom: 0 }}>
              <div className="fh-stat-tile">
                <span className="fh-stat-tile__value">{data.runs}</span>
                <span className="fh-stat-tile__label">{m.libraryStats.cloudRuns}</span>
              </div>
              <div className="fh-stat-tile">
                <span className="fh-stat-tile__value">{data.commands}</span>
                <span className="fh-stat-tile__label">{m.libraryStats.commandsAutomated}</span>
              </div>
              <div className="fh-stat-tile">
                <span className="fh-stat-tile__value">{humanMs(data.estimated_saved_ms)}</span>
                <span className="fh-stat-tile__label">{m.libraryStats.estimatedSaved}</span>
              </div>
              <div className="fh-stat-tile">
                <span className="fh-stat-tile__value">{humanMs(data.total_ms)}</span>
                <span className="fh-stat-tile__label">{m.libraryStats.spentRunning}</span>
              </div>
              {data.failures > 0 ? (
                <div className="fh-stat-tile">
                  <span className="fh-stat-tile__value" style={{ color: 'var(--fh-amber)' }}>
                    {data.failures}
                  </span>
                  <span className="fh-stat-tile__label">{m.libraryStats.failedRuns}</span>
                </div>
              ) : null}
            </div>
            <div style={{ display: 'grid', gap: 'var(--fh-space-1)' }}>
              {data.workflows.slice(0, 5).map((w) => (
                <div
                  key={w.ref}
                  style={{
                    display: 'flex',
                    gap: 'var(--fh-space-2)',
                    flexWrap: 'wrap',
                    paddingBlock: 'var(--fh-space-1)',
                    borderBottom: '1px solid var(--fh-line-subtle)',
                  }}
                >
                  <code className="fh-mono" style={{ flex: 1, minWidth: 160 }}>
                    {w.ref}
                  </code>
                  <span style={{ color: 'var(--fh-text-2)' }}>
                    {fmt(m.libraryStats.runsLine, {
                      runs: w.runs,
                      runWord: w.runs === 1 ? m.libraryStats.runOne : m.libraryStats.runMany,
                      failedPart:
                        w.failures > 0 ? fmt(m.libraryStats.failedPart, { count: w.failures }) : '',
                      date: w.last_run.slice(0, 10),
                    })}
                  </span>
                </div>
              ))}
            </div>
            <p style={{ margin: 0, color: 'var(--fh-text-3)', fontSize: 'var(--md-sys-typescale-body-small-size)' }}>
              {m.libraryStats.footnoteBefore} <code>fg stats</code>
              {m.libraryStats.footnoteAfter}
            </p>
          </>
        )}
      </div>
    </Card>
  );
}
