import { Link, useNavigate } from 'react-router-dom';
import {
  Button,
  Card,
  CommandBar,
  Icon,
  ListItem,
  PageHeader,
  Skeleton,
  StatusChip,
  useToast,
} from '../design';
import { useExplore, useMe, useMySnippets } from '../api/hooks';
import { relativeTime } from '../validation';
import { fmt, m } from '../i18n/messages';

/**
 * Signed-in Home command centre: stat strip, 2fr / 1fr Bento grid
 * (Recent snippets + CLI quick-run / Popular this week), and compact activity.
 */
export default function HomePage() {
  const me = useMe();
  const navigate = useNavigate();
  const toast = useToast();
  const mine = useMySnippets('all', 'updated');
  const popular = useExplore('popular');
  const name = me.data?.display_name || me.data?.username || '';

  const allMine = mine.data?.snippets ?? [];
  const recent = allMine.slice(0, 5);
  const trending = (popular.data?.pages[0]?.snippets ?? []).slice(0, 5);
  const isNewUser = !mine.isPending && recent.length === 0;

  const publicCount = allMine.filter((s) => s.visibility === 'public').length;
  const totalStars = allMine.reduce((acc, s) => acc + s.star_count, 0);
  const totalForks = allMine.reduce((acc, s) => acc + s.fork_count, 0);

  return (
    <div>
      <PageHeader
        title={fmt(m.home.welcome, { name })}
        subtitle={m.home.subtitle}
        actions={
          <Button variant="filled" icon="add" onClick={() => navigate('/new')}>
            {m.home.newSnippet}
          </Button>
        }
      />

      {isNewUser ? (
        <Card variant="filled">
          <h2 style={{ marginTop: 0 }}>{m.home.firstStepsTitle}</h2>
          <ol style={{ display: 'grid', gap: 'var(--fh-space-4)', paddingInlineStart: 'var(--fh-space-5)' }}>
            <li>
              <strong>{m.home.step1Strong}</strong> {m.home.step1Rest}
              <div style={{ marginTop: 'var(--fh-space-2)' }}>
                <CommandBar command="fg login" onCopied={() => toast({ message: m.home.copiedRunCommand })} />
              </div>
            </li>
            <li>
              <strong>{m.home.step2Strong}</strong> {m.home.step2RestBefore} <code>:done</code>:
              <div style={{ marginTop: 'var(--fh-space-2)' }}>
                <CommandBar command="fg record my-workflow" onCopied={() => toast({ message: m.home.copiedRunCommand })} />
              </div>
            </li>
          </ol>
          <p style={{ marginBottom: 0 }}>
            <Button variant="filled" onClick={() => navigate('/new')}>
              {m.home.createOnWeb}
            </Button>
          </p>
        </Card>
      ) : (
        <>
          <div className="fh-stats-strip">
            <div className="fh-stat-tile">
              <span className="fh-stat-tile__value">{allMine.length}</span>
              <span className="fh-stat-tile__label">{m.home.statSnippets}</span>
            </div>
            <div className="fh-stat-tile">
              <span className="fh-stat-tile__value">{publicCount}</span>
              <span className="fh-stat-tile__label">{m.home.statPublic}</span>
            </div>
            <div className="fh-stat-tile">
              <span className="fh-stat-tile__value">{totalStars}</span>
              <span className="fh-stat-tile__label">{m.home.statStars}</span>
            </div>
            <div className="fh-stat-tile">
              <span className="fh-stat-tile__value">{totalForks}</span>
              <span className="fh-stat-tile__label">{m.home.statForks}</span>
            </div>
          </div>

          <div className="fh-home-grid">
            <Card variant="outlined">
              <div className="fh-card-head">
                <h2 className="fh-card-head__title">{m.home.recentTitle}</h2>
              </div>
              {mine.isPending ? (
                <Skeleton lines={4} />
              ) : (
                <>
                  <md-list class="fh-list-enter">
                    {recent.map((s) => (
                      <ListItem
                        key={s.name}
                        headline={s.name}
                        supportingText={fmt(m.home.recentLine, {
                          description: s.description || m.home.noDescription,
                          version: s.version,
                          when: relativeTime(s.updated_at),
                        })}
                        leading={<Icon name={s.summary?.mode === 'steps' ? 'library_books' : 'terminal'} />}
                        trailing={<StatusChip visibility={s.visibility} />}
                        onClick={() => navigate(`/${s.owner}/${s.name}`)}
                      />
                    ))}
                  </md-list>
                  <div className="fh-card-foot">
                    <Link className="fh-ghost-link" to="/dashboard">
                      <span>{m.home.viewAllLibrary}</span>
                      <Icon name="chevron_right" />
                    </Link>
                  </div>
                </>
              )}
            </Card>

            <div className="fh-home-rail">
              <Card variant="filled">
                <div className="fh-card-head">
                  <h2 className="fh-card-head__title">{m.home.runFromCliTitle}</h2>
                </div>
                <p style={{ marginTop: 0, color: 'var(--fh-text-2)' }}>{m.home.runFromCliBody}</p>
                <CommandBar
                  command="fg ubuntu-setup"
                  copyLabel={m.home.copyRunCommand}
                  onCopied={() => toast({ message: m.home.copiedRunCommand })}
                />
              </Card>

              <Card variant="outlined">
                <div className="fh-card-head">
                  <h2 className="fh-card-head__title">{m.home.popularTitle}</h2>
                </div>
                {popular.isPending ? (
                  <Skeleton lines={3} />
                ) : trending.length === 0 ? (
                  <p style={{ margin: 0, color: 'var(--fh-text-2)' }}>{m.home.popularEmpty}</p>
                ) : (
                  <>
                    <md-list class="fh-list-enter">
                      {trending.map((s) => (
                        <ListItem
                          key={`${s.owner}/${s.name}`}
                          headline={s.name}
                          supportingText={fmt(m.home.byLine, {
                            owner: s.owner,
                            when: relativeTime(s.updated_at),
                          })}
                          leading={<Icon name="terminal" />}
                          trailing={
                            <span className="fh-row-meta fh-mono">
                              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--fh-space-1)' }}>
                                <Icon name="star" /> {s.star_count}
                              </span>
                              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--fh-space-1)' }}>
                                <Icon name="call_split" /> {s.fork_count}
                              </span>
                            </span>
                          }
                          onClick={() => navigate(`/${s.owner}/${s.name}`)}
                        />
                      ))}
                    </md-list>
                    <div className="fh-card-foot">
                      <Link className="fh-ghost-link" to="/explore">
                        <span>{m.home.moreExplore}</span>
                        <Icon name="chevron_right" />
                      </Link>
                    </div>
                  </>
                )}
              </Card>
            </div>
          </div>

          <Card variant="outlined">
            <div className="fh-card-head">
              <h2 className="fh-card-head__title">{m.home.activityTitle}</h2>
            </div>
            <md-list class="fh-list-enter">
              {recent.map((s) => (
                <ListItem
                  key={s.name}
                  headline={fmt(m.home.reachedVersion, { name: s.name, version: s.version })}
                  supportingText={relativeTime(s.updated_at)}
                  leading={<Icon name="history" />}
                  onClick={() => navigate(`/${s.owner}/${s.name}`)}
                />
              ))}
            </md-list>
          </Card>
        </>
      )}
    </div>
  );
}
